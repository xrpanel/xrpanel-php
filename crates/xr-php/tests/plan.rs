//! Only what changed is built again, and nothing that changed is left out.

use std::path::Path;

use xr_php::Catalogue;
use xr_php::plan::{matrix, plan};

fn catalogue() -> Catalogue {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
    Catalogue::read(&directory).expect("the recipes are read")
}

/// What is built after a change, as `8.4 almalinux-10`.
fn after(change: impl FnOnce(&mut Catalogue)) -> Vec<String> {
    let before = catalogue();
    let mut now = catalogue();
    // A second line, to see that a change in one does not build the other.
    let mut before_with_two = before.clone();
    for catalogue in [&mut now, &mut before_with_two] {
        let mut other = catalogue.versions["8.4"].clone();
        "8.5".clone_into(&mut other.line);
        "8.5.14".clone_into(&mut other.version);
        catalogue.versions.insert("8.5".to_owned(), other);
    }
    change(&mut now);
    plan(&now, Some(&before_with_two))
        .into_iter()
        .map(|build| format!("{} {}", build.php, build.system))
        .collect()
}

#[test]
fn without_a_before_everything_is_built() {
    let catalogue = catalogue();
    let expected = catalogue.versions.len() * catalogue.systems.len();
    assert_eq!(plan(&catalogue, None).len(), expected);
}

#[test]
fn nothing_changed() {
    assert_eq!(after(|_| ()), Vec::<String>::new());
}

#[test]
fn a_new_version_of_php_builds_its_line() {
    let builds = after(|now| {
        let version = now.versions.get_mut("8.4").expect("8.4 is there");
        "8.4.30".clone_into(&mut version.version);
    });
    assert_eq!(builds, ["8.4 almalinux-10", "8.4 almalinux-9"]);
}

/// The same version with another digest is another file.
#[test]
fn another_digest_builds() {
    let builds = after(|now| {
        now.versions.get_mut("8.5").expect("8.5 is there").sha256 = "0".repeat(64);
    });
    assert_eq!(builds, ["8.5 almalinux-10", "8.5 almalinux-9"]);
}

#[test]
fn a_new_image_builds_its_system() {
    let builds = after(|now| {
        let system = now.systems.get_mut("almalinux-9").expect("9 is there");
        system.build_image.push('0');
    });
    assert_eq!(builds, ["8.4 almalinux-9", "8.5 almalinux-9"]);
    let builds = after(|now| {
        let system = now.systems.get_mut("almalinux-10").expect("10 is there");
        system.test_image.push('0');
    });
    assert_eq!(builds, ["8.4 almalinux-10", "8.5 almalinux-10"]);
}

#[test]
fn the_base_builds_everything() {
    let builds = after(|now| now.base.configure.push("--with-something".to_owned()));
    assert_eq!(builds.len(), 4);
}

#[test]
fn an_extension_and_a_library_build_the_lines_that_have_them() {
    let builds = after(|now| {
        now.extensions.get_mut("gd").expect("gd is there").modules[0].priority = 21;
    });
    assert_eq!(builds, ["8.4 almalinux-10", "8.4 almalinux-9"]);
    let builds = after(|now| {
        now.libraries
            .get_mut("libsodium")
            .expect("it is there")
            .sha256 = "0".repeat(64);
    });
    assert_eq!(builds, ["8.4 almalinux-10", "8.4 almalinux-9"]);
}

#[test]
fn a_line_and_a_system_that_did_not_exist() {
    let builds = after(|now| {
        let mut other = now.versions["8.4"].clone();
        "8.6".clone_into(&mut other.line);
        now.versions.insert("8.6".to_owned(), other);
    });
    assert_eq!(builds, ["8.6 almalinux-10", "8.6 almalinux-9"]);
}

#[test]
fn the_matrix_is_what_the_ci_reads() {
    let catalogue = catalogue();
    assert_eq!(
        matrix(&plan(&catalogue, None)),
        r#"{"include":[{"php":"8.4","system":"almalinux-10"},{"php":"8.4","system":"almalinux-9"}]}"#
    );
    assert_eq!(matrix(&[]), r#"{"include":[]}"#);
}
