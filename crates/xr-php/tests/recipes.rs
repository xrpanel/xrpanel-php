//! The recipes of this repository, as they are.

use std::path::{Path, PathBuf};

use xr_php::packages::packages;
use xr_php::{Catalogue, rules};

fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes")
}

#[test]
fn the_recipes_follow_every_rule() {
    let catalogue = Catalogue::read(&directory()).expect("the recipes are read");
    assert_eq!(rules::check(&catalogue), []);
}

#[test]
fn the_first_twelve_are_installed_unless_someone_says_otherwise() {
    let catalogue = Catalogue::read(&directory()).expect("the recipes are read");
    for name in rules::FIRST_TWELVE {
        let in_base = catalogue.base.modules.iter().any(|module| module == name);
        let by_default = catalogue
            .extensions
            .get(name)
            .is_some_and(|extension| extension.default);
        assert!(in_base || by_default, "{name}");
    }
}

#[test]
fn a_version_and_a_system_make_the_expected_packages() {
    let catalogue = Catalogue::read(&directory()).expect("the recipes are read");
    let made = packages(
        &catalogue,
        &catalogue.versions["8.4"],
        &catalogue.systems["almalinux-10"],
    );
    let find = |name: &str| {
        made.iter()
            .find(|package| package.name == name)
            .unwrap_or_else(|| panic!("{name}"))
    };

    let library = &catalogue.libraries["libsodium"];

    assert_eq!(made[0].name, "xr-php84", "the base comes first");
    assert!(find("xr-php84").needs.is_empty());
    assert_eq!(
        find("xr-php84").version,
        format!(
            "{}-{}.el10",
            catalogue.versions["8.4"].version, catalogue.versions["8.4"].release
        )
    );
    assert!(!find("xr-php84-devel").default);
    assert_eq!(find("xr-php84-mysqlnd").needs, ["xr-php84", "xr-php84-pdo"]);
    assert_eq!(
        find("xr-php84-sodium").needs,
        ["xr-php84", "xr-lib-libsodium"]
    );
    assert_eq!(
        find("xr-lib-libsodium").version,
        format!("{}-{}.el10", library.version, library.release),
        "a library has its own version"
    );

    let mut names: Vec<&str> = made.iter().map(|package| package.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), made.len(), "no package twice");
}
