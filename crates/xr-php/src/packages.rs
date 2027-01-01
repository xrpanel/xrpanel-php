//! The packages that come out of the recipes: one PHP line on one system.

use serde::{Deserialize, Serialize};

use crate::catalogue::Catalogue;
use crate::layout::{Layout, library_package};
use crate::recipe::{Group, Library, System, Version};

/// What a package is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// The FPM, the command line and what every PHP has.
    Base,
    /// An extension, on while the package is there.
    Extension,
    /// A library of ours, that comes along with what uses it.
    Library,
    /// What is only for compiling with any of the others.
    Devel,
}

/// A package to build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The name, `xr-php84-gd`.
    pub name: String,
    /// The version with the release and the mark of the system,
    /// `8.4.29-1.el10`.
    pub version: String,
    /// What it is.
    pub kind: Kind,
    /// The PHP line it is for. A library is for all of them.
    pub php: Option<String>,
    /// The name of the extension, `gd`.
    pub extension: Option<String>,
    /// The group the extension is shown in.
    pub group: Option<Group>,
    /// One line saying what it is.
    pub summary: String,
    /// The licenses, as an SPDX expression.
    pub license: String,
    /// Is it installed unless someone says otherwise?
    pub default: bool,
    /// Is it only for who is writing a site?
    pub development: bool,
    /// The packages of ours it needs.
    pub needs: Vec<String>,
}

impl Package {
    /// One that is not an extension, that nobody asked for.
    fn plain(name: String, version: &str, kind: Kind, summary: String, license: &str) -> Self {
        Self {
            name,
            version: version.to_owned(),
            kind,
            php: None,
            extension: None,
            group: None,
            summary,
            license: license.to_owned(),
            default: false,
            development: false,
            needs: vec![],
        }
    }
}

/// The packages of a PHP line on a system: the base, the one to compile
/// extensions, the extensions, and the libraries they need.
#[must_use]
pub fn packages(catalogue: &Catalogue, version: &Version, system: &System) -> Vec<Package> {
    let line = &version.line;
    let layout = Layout::new(line);
    let full = format!("{}-{}.{}", version.version, version.release, system.tag);
    let base = layout.base_package();
    let mut packages = vec![
        Package {
            php: Some(line.clone()),
            default: true,
            ..Package::plain(
                base.clone(),
                &full,
                Kind::Base,
                format!("PHP {line}: the FPM, the command line and what every PHP has"),
                &version.license,
            )
        },
        Package {
            php: Some(line.clone()),
            needs: vec![base.clone()],
            ..Package::plain(
                layout.devel_package(),
                &full,
                Kind::Devel,
                format!("What is needed to compile extensions for PHP {line}"),
                &version.license,
            )
        },
    ];
    for extension in catalogue.extensions_of(line) {
        let mut needs = vec![base.clone()];
        needs.extend(
            catalogue
                .uses(extension, line)
                .into_iter()
                .map(|name| layout.extension_package(name)),
        );
        needs.extend(extension.libraries.iter().map(|name| library_package(name)));
        let name = layout.extension_package(&extension.name);
        let (own, license) = match &extension.outside {
            Some(outside) => (
                format!("{}-{}.{}", outside.version, outside.release, system.tag),
                &outside.license,
            ),
            None => (full.clone(), &version.license),
        };
        if extension.outside.is_some() && catalogue.lends_headers(&extension.name) {
            packages.push(Package {
                php: Some(line.clone()),
                needs: vec![name.clone()],
                ..Package::plain(
                    format!("{name}-devel"),
                    &own,
                    Kind::Devel,
                    format!("The headers of {}, for PHP {line}", extension.name),
                    license,
                )
            });
        }
        packages.push(Package {
            php: Some(line.clone()),
            extension: Some(extension.name.clone()),
            group: Some(extension.group),
            default: extension.default,
            development: !extension.for_production,
            needs,
            ..Package::plain(
                name,
                &own,
                Kind::Extension,
                extension.summary.clone(),
                license,
            )
        });
    }
    for library in catalogue.libraries_of(line) {
        packages.extend(of_library(library, system));
    }
    packages
}

/// The package of a library, and the one to compile with it.
fn of_library(library: &Library, system: &System) -> [Package; 2] {
    let name = library_package(&library.name);
    let own = format!(
        "{}-{}.{}",
        library.package_version(),
        library.release,
        system.tag
    );
    let needed = || library.needs.iter().map(|need| library_package(need));
    [
        Package {
            needs: [name.clone()]
                .into_iter()
                .chain(needed().map(|need| format!("{need}-devel")))
                .collect(),
            ..Package::plain(
                format!("{name}-devel"),
                &own,
                Kind::Devel,
                format!("What is needed to compile with {name}"),
                &library.license,
            )
        },
        Package {
            needs: needed().collect(),
            ..Package::plain(
                name,
                &own,
                Kind::Library,
                library.summary.clone(),
                &library.license,
            )
        },
    ]
}
