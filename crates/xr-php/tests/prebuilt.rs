//! The extension whose author gives the module ready.

use std::path::Path;

use xr_php::Catalogue;
use xr_php::outside::spec;
use xr_php::prebuilt::address;

fn catalogue() -> Catalogue {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
    Catalogue::read(&directory).expect("the recipes are read")
}

fn written(catalogue: &Catalogue, name: &str, line: &str) -> String {
    let extension = &catalogue.extensions[name];
    let outside = extension.outside.as_ref().expect("it is from outside");
    let system = &catalogue.systems["almalinux-10"];
    spec(
        catalogue,
        extension,
        outside,
        &catalogue.versions[line],
        system,
    )
}

/// Its license does not let anyone change it.
#[test]
fn not_one_byte_of_it_changes() {
    let text = written(&catalogue(), "ioncube", "8.4");
    assert!(text.contains("\n%global __os_install_post %{nil}\n"));
    for word in ["\nstrip", "phpize", "configure", "make ", "patch", "sed "] {
        assert!(!text.contains(word), "{word}");
    }
    let file = "%{buildroot}/opt/xrpanel/php/84/lib/modules/ioncube.so";
    assert!(text.contains(&format!("\ncmp ioncube_loader_lin_8.4.so {file}\n")));
}

/// The license goes with it, and nothing says it is ours.
#[test]
fn its_license_goes_with_it() {
    let text = written(&catalogue(), "ioncube", "8.4");
    assert!(text.contains("\nLicense: LicenseRef-ionCube-PHP-Loader\n"));
    assert!(text.contains("\ncp LICENSE.txt xr-licenses/\n"));
    assert!(text.contains("\n%license xr-licenses/*\n"));
    assert!(text.contains("\nSummary: Runs the PHP files that were encoded with ionCube"));
}

#[test]
fn each_line_has_its_own_module() {
    let catalogue = catalogue();
    for line in &catalogue.extensions["ioncube"].php {
        let text = written(&catalogue, "ioncube", line);
        for other in catalogue.versions.keys() {
            let named = text.contains(&format!("ioncube_loader_lin_{other}.so"));
            assert_eq!(named, other == line, "{other} in the one of {line}");
        }
    }
}

/// It refuses to be anything but the first Zend extension.
#[test]
fn it_is_loaded_before_every_other() {
    let catalogue = catalogue();
    let first = catalogue.extensions["ioncube"].modules[0].ini();
    assert_eq!(first, "05-ioncube.ini");
    let mut all: Vec<String> = catalogue
        .extensions
        .values()
        .flat_map(|extension| &extension.modules)
        .map(xr_php::recipe::Module::ini)
        .collect();
    all.sort();
    assert_eq!(all.first(), Some(&first));
}

#[test]
fn only_one_may_come_ready() {
    assert!(address("ioncube", "15.5.1").is_some_and(|it| it.ends_with("_15.5.1.tar.gz")));
    assert_eq!(address("redis", "6.4.0"), None);
}
