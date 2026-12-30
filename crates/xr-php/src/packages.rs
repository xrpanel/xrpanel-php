//! The packages that come out of the recipes: one PHP line on one system.

use crate::catalogue::Catalogue;
use crate::layout::{Layout, library_package};
use crate::recipe::{System, Version};

/// A package to build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The name, `xr-php84-gd`.
    pub name: String,
    /// The version with the release and the mark of the system,
    /// `8.4.29-1.el10`.
    pub version: String,
    /// Is it installed unless someone says otherwise?
    pub default: bool,
    /// Is it only for who is writing a site?
    pub development: bool,
    /// The packages of ours it needs.
    pub needs: Vec<String>,
}

/// The packages of a PHP line on a system: the base, the one to compile
/// extensions, the extensions, and the libraries they need.
#[must_use]
pub fn packages(catalogue: &Catalogue, version: &Version, system: &System) -> Vec<Package> {
    let layout = Layout::new(&version.line);
    let full = format!("{}-{}.{}", version.version, version.release, system.tag);
    let base = layout.base_package();
    let mut packages = vec![
        Package {
            name: base.clone(),
            version: full.clone(),
            default: true,
            development: false,
            needs: vec![],
        },
        Package {
            name: layout.devel_package(),
            version: full.clone(),
            default: false,
            development: false,
            needs: vec![base.clone()],
        },
    ];
    for extension in catalogue.extensions_of(&version.line) {
        let mut needs = vec![base.clone()];
        needs.extend(
            catalogue
                .uses(extension, &version.line)
                .into_iter()
                .map(|name| layout.extension_package(name)),
        );
        needs.extend(extension.libraries.iter().map(|name| library_package(name)));
        let name = layout.extension_package(&extension.name);
        let version = match &extension.outside {
            Some(outside) => format!("{}-{}.{}", outside.version, outside.release, system.tag),
            None => full.clone(),
        };
        if extension.outside.is_some() && catalogue.lends_headers(&extension.name) {
            packages.push(Package {
                name: format!("{name}-devel"),
                version: version.clone(),
                default: false,
                development: false,
                needs: vec![name.clone()],
            });
        }
        packages.push(Package {
            name,
            version,
            default: extension.default,
            development: !extension.for_production,
            needs,
        });
    }
    for library in catalogue.libraries_of(&version.line) {
        let name = library_package(&library.name);
        let version = format!(
            "{}-{}.{}",
            library.package_version(),
            library.release,
            system.tag
        );
        packages.push(Package {
            name: format!("{name}-devel"),
            version: version.clone(),
            default: false,
            development: false,
            needs: [name.clone()]
                .into_iter()
                .chain(
                    library
                        .needs
                        .iter()
                        .map(|need| format!("{}-devel", library_package(need))),
                )
                .collect(),
        });
        packages.push(Package {
            name,
            version,
            default: false,
            development: false,
            needs: library
                .needs
                .iter()
                .map(|need| library_package(need))
                .collect(),
        });
    }
    packages
}
