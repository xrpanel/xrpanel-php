//! The build image is written from the recipes.

use std::path::Path;

use xr_php::containerfile::{containerfile, installed};
use xr_php::{Catalogue, packages};

fn catalogue() -> Catalogue {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
    Catalogue::read(&directory).expect("the recipes are read")
}

#[test]
fn it_starts_from_the_pinned_image_of_the_system() {
    let catalogue = catalogue();
    for system in catalogue.systems.values() {
        let text = containerfile(&catalogue, system).expect("the family is known");
        let from = format!(
            "FROM --platform={} {}\n",
            system.build_platform, system.build_image
        );
        assert!(text.contains(&from), "{text}");
        assert_eq!(text.matches("FROM ").count(), 1);
    }
}

#[test]
fn it_installs_everything_the_recipes_ask_for() {
    let catalogue = catalogue();
    let system = &catalogue.systems["almalinux-10"];
    let text = containerfile(&catalogue, system).expect("the family is known");
    let asked = catalogue
        .extensions
        .values()
        .map(|extension| &extension.build)
        .chain([
            &catalogue.base.build,
            &catalogue.base.tools,
            &catalogue.base.requires,
        ])
        .flat_map(|lists| &lists["almalinux"]);
    for package in asked {
        assert!(
            text.contains(&format!("\n        {package} \\\n")),
            "{package}"
        );
    }
    assert!(installed(&catalogue, system).contains("gcc"));
    // What we build ourselves is not looked for in the system.
    for package in packages::packages(&catalogue, &catalogue.versions["8.4"], system) {
        assert!(!text.contains(&package.name), "{}", package.name);
    }
    assert!(!text.contains("epel"), "no repository of others");
}
