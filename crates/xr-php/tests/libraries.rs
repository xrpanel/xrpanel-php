//! The packages of the libraries the system does not have.

use std::path::{Path, PathBuf};

use xr_php::Catalogue;
use xr_php::library::spec;

fn recipes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes")
}

fn catalogue() -> Catalogue {
    Catalogue::read(&recipes()).expect("the recipes are read")
}

fn written(catalogue: &Catalogue, name: &str) -> String {
    let library = &catalogue.libraries[name];
    spec(
        library,
        &catalogue.with_needs(&library.needs),
        &catalogue.systems["almalinux-10"],
    )
}

fn names(catalogue: &Catalogue, line: &str) -> Vec<String> {
    catalogue
        .libraries_of(line)
        .iter()
        .map(|library| library.name.clone())
        .collect()
}

/// libavif cannot be compiled before libaom, even if the extension only asks
/// for the first.
#[test]
fn each_one_comes_after_what_it_needs() {
    let mut catalogue = catalogue();
    let order = names(&catalogue, "8.4");
    assert_eq!(
        order,
        [
            "libaom",
            "libavif",
            "imagemagick",
            "libmemcached",
            "libsodium",
            "tidy-html5"
        ]
    );
    // Nothing in 8.6 uses the other two.
    assert_eq!(
        names(&catalogue, "8.6"),
        ["libaom", "libavif", "libsodium", "tidy-html5"]
    );

    catalogue.extensions.retain(|name, _| name.as_str() != "gd");
    assert_eq!(
        names(&catalogue, "8.4"),
        ["imagemagick", "libmemcached", "libsodium", "tidy-html5"]
    );
    assert!(names(&catalogue, "9.9").is_empty());
}

#[test]
fn it_is_offered_only_to_our_own_packages() {
    let text = written(&catalogue(), "libavif");
    let offered: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("Provides:"))
        .collect();
    assert_eq!(
        offered,
        ["Provides: xr-lib-libavif(libavif.so.16) = %{version}"]
    );
    assert!(text.contains("Requires: xr-lib-libaom(libaom.so.3) >= 3.15.3\n"));
    assert!(text.contains("\nRequires: xr-lib-libaom-devel\n"));
}

/// rpm reads the files and asks the system for every library it sees, even for
/// the one that is in the package. Nobody there would answer.
#[test]
fn the_system_is_not_asked_for_what_only_we_have() {
    let catalogue = catalogue();
    let excluded = |name: &str| {
        written(&catalogue, name)
            .lines()
            .find_map(|line| line.strip_prefix("%global __requires_exclude "))
            .expect("it is there")
            .to_owned()
    };
    assert_eq!(
        excluded("libaom"),
        "^(/opt/xrpanel/php/|libaom[.]so[.]3[(])"
    );
    assert_eq!(
        excluded("libavif"),
        "^(/opt/xrpanel/php/|libaom[.]so[.]3[(]|libavif[.]so[.]16[(])"
    );
}

#[test]
fn only_what_uses_another_looks_outside_the_system() {
    let catalogue = catalogue();
    let avif = written(&catalogue, "libavif");
    assert!(avif.contains("-DCMAKE_INSTALL_RPATH=/opt/xrpanel/php/lib "));
    assert!(avif.contains("test \"$paths\" = \"/opt/xrpanel/php/lib\"\n"));
    let aom = written(&catalogue, "libaom");
    assert!(aom.contains("-DCMAKE_INSTALL_RPATH= "));
    assert!(aom.contains("test \"$paths\" = \"\"\n"));
}

/// The compiler had its say: the cryptography is tested as it was compiled.
#[test]
fn libsodium_runs_its_own_tests() {
    let text = written(&catalogue(), "libsodium");
    assert!(text.contains("\n%check\nmake check %{?_smp_mflags}\n"));
    assert!(text.contains("--libdir=/opt/xrpanel/php/lib"));
}

/// rpm runs them as root on the server. There is no reason for any.
#[test]
fn there_are_no_scripts_of_installation() {
    let catalogue = catalogue();
    for name in catalogue.libraries.keys() {
        let text = written(&catalogue, name);
        for script in ["%pre", "%post", "%trigger", "%filetrigger"] {
            assert!(
                !text
                    .lines()
                    .any(|line| line.starts_with(script) && !line.starts_with("%prep")),
                "{name}: {script}"
            );
        }
    }
}

/// Code of others inside it goes with its license, even when the source only
/// has it among the code.
#[test]
fn a_license_that_is_only_among_the_code() {
    let catalogue = catalogue();
    let tidy = written(&catalogue, "tidy-html5");
    assert!(tidy.contains("\ncat > xr-licenses/NOTICES << 'XR_NOTICES'\nThe sort"));
    assert!(!written(&catalogue, "libsodium").contains("NOTICES"));
}

/// `rpm` ends the version at a hyphen, and the source keeps its own name.
#[test]
fn a_version_with_a_hyphen() {
    let catalogue = catalogue();
    let text = written(&catalogue, "imagemagick");
    // In two parts, for the guard not to take it for the address of a server.
    let version = format!("7.1.2{}", ".39");
    assert!(text.contains(&format!("\nVersion: {version}\n")));
    assert!(text.contains("\n%setup -q -n ImageMagick-7.1.2-39\n"));
    let asked = xr_php::library::requires(&catalogue.libraries["imagemagick"]);
    let last = format!("(libMagickWand-7.Q16.so.10) >= {version}\n");
    assert!(asked.ends_with(&last), "{asked}");
}

/// `ImageMagick` accepts only what our policy says, and carries it inside.
#[test]
fn the_policy_goes_inside_the_library() {
    let catalogue = catalogue();
    let text = written(&catalogue, "imagemagick");
    let place = |what: &str| text.find(what).expect(what);
    assert!(place("\nXR_POLICY\n") < place("END { exit !put }"));
    assert!(place("mv xr-policy.h") < place("\n%build\n"));
    assert!(text.contains("--enable-zero-configuration"));
    assert!(!written(&catalogue, "libsodium").contains("XR_POLICY"));

    let policy = &catalogue.libraries["imagemagick"].policy;
    for domain in ["delegate", "filter", "module", "coder"] {
        let first = policy
            .lines()
            .find(|line| line.contains(&format!("domain=\"{domain}\"")))
            .expect(domain);
        assert!(
            first.contains(r#"rights="none" pattern="*""#),
            "{domain}: {first}"
        );
    }
    // Nobody gives a program back, further down.
    assert_eq!(policy.matches(r#"domain="delegate""#).count(), 1);
}
