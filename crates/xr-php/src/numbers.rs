//! A package that changes has to get a new number.
//!
//! What was published does not change, so a change under the same number would
//! reach nobody, and nobody would know. This compares the recipes with the ones of
//! the last publication.

use std::collections::BTreeMap;

use crate::catalogue::Catalogue;
use crate::layout::{Layout, library_package};
use crate::recipe::{System, Version};
use crate::{library, outside, spec};

/// The number of each package, and everything the recipes say of what is in it.
fn all(catalogue: &Catalogue) -> BTreeMap<String, (String, String)> {
    let mut all = BTreeMap::new();
    for system in catalogue.systems.values() {
        for version in catalogue.versions.values() {
            of_a_line(catalogue, version, system, &mut all);
        }
        for library in catalogue.all_libraries() {
            let needs = catalogue.with_needs(&library.needs);
            let number = format!("{}-{}", library.package_version(), library.release);
            let text = library::spec(library, &needs, system);
            all.insert(
                format!("{} on {}", library_package(&library.name), system.id),
                (number, format!("{}\n{text}", library.sha256)),
            );
        }
    }
    all
}

fn of_a_line(
    catalogue: &Catalogue,
    version: &Version,
    system: &System,
    all: &mut BTreeMap<String, (String, String)>,
) {
    let layout = Layout::new(&version.line);
    // The base and what comes with PHP have one number, and one text.
    all.insert(
        format!("{} on {}", layout.base_package(), system.id),
        (
            format!("{}-{}", version.version, version.release),
            format!(
                "{}\n{}",
                version.sha256,
                spec::spec(catalogue, version, system)
            ),
        ),
    );
    for extension in catalogue.extensions_of(&version.line) {
        if let Some(from) = &extension.outside {
            let text = outside::spec(catalogue, extension, from, version, system);
            all.insert(
                format!(
                    "{} on {}",
                    layout.extension_package(&extension.name),
                    system.id
                ),
                (
                    format!("{}-{}", from.version, from.release),
                    format!("{}\n{text}", from.sha256),
                ),
            );
        }
    }
}

/// The packages that are not what was published, and have the same number.
#[must_use]
pub fn forgotten(now: &Catalogue, published: &Catalogue) -> Vec<String> {
    let before = all(published);
    all(now)
        .into_iter()
        .filter_map(|(package, (number, text))| {
            let (old_number, old_text) = before.get(&package)?;
            (*old_number == number && *old_text != text).then(|| {
                format!("{package} changed, and its number is still {number}: raise its release")
            })
        })
        .collect()
}
