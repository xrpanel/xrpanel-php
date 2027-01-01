//! What has to be built again after a change in the recipes.
//!
//! The packages of a PHP line on a system come from everything the recipes say
//! about the two. When all of that is what it was before, building again would
//! make the same packages.

use crate::catalogue::Catalogue;
use crate::containerfile::containerfile;
use crate::outside;
use crate::recipe::{System, Version};
use crate::spec::spec;

/// A PHP line on a system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// The PHP line, `8.4`.
    pub php: String,
    /// The system, `almalinux-10`.
    pub system: String,
}

/// What to build: everything, or only what is not what it was before.
#[must_use]
pub fn plan(now: &Catalogue, before: Option<&Catalogue>) -> Vec<Build> {
    let mut builds = Vec::new();
    for version in now.versions.values() {
        for system in now.systems.values() {
            let same = before.is_some_and(|before| {
                let version_before = before.versions.get(&version.line);
                let system_before = before.systems.get(&system.id);
                version_before
                    .zip(system_before)
                    .is_some_and(|(old_version, old_system)| {
                        everything(now, version, system)
                            == everything(before, old_version, old_system)
                    })
            });
            if !same {
                builds.push(Build {
                    php: version.line.clone(),
                    system: system.id.clone(),
                });
            }
        }
    }
    builds
}

/// Everything that decides what the packages are and how they are tested.
fn everything(catalogue: &Catalogue, version: &Version, system: &System) -> String {
    let extensions: Vec<_> = catalogue.extensions_of(&version.line).collect();
    let libraries = catalogue.libraries_of(&version.line);
    let outside: Vec<String> = outside::order(catalogue, &version.line)
        .into_iter()
        .filter_map(|(extension, _)| Some((extension, extension.outside.as_ref()?)))
        .map(|(extension, from)| outside::spec(catalogue, extension, from, version, system))
        .collect();
    format!(
        "{}\n{:?}\n{}\n{}\n{extensions:?}\n{libraries:?}\n{}",
        spec(catalogue, version, system),
        containerfile(catalogue, system),
        version.sha256,
        system.test_image,
        outside.concat(),
    )
}

/// The builds in the format of a matrix of GitHub Actions. The names were
/// checked by the rules: there is nothing in them to escape.
#[must_use]
pub fn matrix(builds: &[Build]) -> String {
    let include: Vec<String> = builds
        .iter()
        .map(|build| format!(r#"{{"php":"{}","system":"{}"}}"#, build.php, build.system))
        .collect();
    format!(r#"{{"include":[{}]}}"#, include.join(","))
}
