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
            needs: vec![],
        },
        Package {
            name: layout.devel_package(),
            version: full.clone(),
            default: false,
            needs: vec![base.clone()],
        },
    ];
    let mut libraries = Vec::new();
    for extension in catalogue.extensions_of(&version.line) {
        let mut needs = vec![base.clone()];
        needs.extend(
            extension
                .needs
                .iter()
                .map(|name| layout.extension_package(name)),
        );
        needs.extend(extension.libraries.iter().map(|name| library_package(name)));
        packages.push(Package {
            name: layout.extension_package(&extension.name),
            version: full.clone(),
            default: extension.default,
            needs,
        });
        for name in &extension.libraries {
            if !libraries.contains(name) {
                libraries.push(name.clone());
            }
        }
    }
    for name in libraries {
        if let Some(library) = catalogue.libraries.get(&name) {
            packages.push(Package {
                name: library_package(&name),
                version: format!("{}-{}.{}", library.version, library.release, system.tag),
                default: false,
                needs: vec![],
            });
        }
    }
    packages
}
