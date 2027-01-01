//! The image the packages are compiled in: the official image of the system,
//! by its digest, with everything the recipes ask for. It is written from the
//! recipes, so the list of what to install exists in one place.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::catalogue::Catalogue;
use crate::recipe::System;

/// Does anything here know how to install packages on this family?
#[must_use]
pub fn knows(family: &str) -> bool {
    prepare(family).is_some()
}

/// The commands before and after the list of packages.
fn prepare(family: &str) -> Option<(&'static str, &'static str)> {
    match family {
        // CRB has the headers of a few libraries. It is on here, and never on
        // a server: what the packages need when running comes from the base.
        "almalinux" => Some((
            "dnf -y install dnf-plugins-core \\\n    && dnf config-manager --set-enabled crb \\\n    \
             && dnf -y install --allowerasing",
            "dnf clean all",
        )),
        _ => None,
    }
}

/// Everything the recipes ask to install on this system, once, in order.
#[must_use]
pub fn installed(catalogue: &Catalogue, system: &System) -> BTreeSet<String> {
    let base = [
        &catalogue.base.tools,
        &catalogue.base.build,
        // Some tests install our packages in the image, without network.
        &catalogue.base.requires,
    ];
    let extensions = catalogue
        .extensions
        .values()
        .map(|extension| &extension.build);
    let libraries = catalogue.libraries.values().map(|library| &library.build);
    base.into_iter()
        .chain(extensions)
        .chain(libraries)
        .filter_map(|lists| lists.get(&system.family))
        .flatten()
        .cloned()
        .collect()
}

/// The file `docker build` reads. `None` for a family nothing knows, which the
/// rules refuse before getting here.
#[must_use]
pub fn containerfile(catalogue: &Catalogue, system: &System) -> Option<String> {
    let (before, after) = prepare(&system.family)?;
    let mut text = String::new();
    // Writing to a String never fails.
    let _ = writeln!(text, "# Written by xr-php from the recipes. Do not edit.");
    let _ = writeln!(
        text,
        "FROM --platform={} {}",
        system.build_platform, system.build_image
    );
    let _ = write!(text, "RUN {before}");
    for package in installed(catalogue, system) {
        let _ = write!(text, " \\\n        {package}");
    }
    let _ = writeln!(text, " \\\n    && {after}");
    Some(text)
}
