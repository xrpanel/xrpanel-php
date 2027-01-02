//! A package that changed and kept its number would reach nobody.

use std::path::Path;

use xr_php::Catalogue;
use xr_php::numbers::forgotten;

fn catalogue() -> Catalogue {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
    Catalogue::read(&directory).expect("the recipes are read")
}

/// What is said after a change, with the number as it was.
fn after(change: impl FnOnce(&mut Catalogue)) -> Vec<String> {
    let mut now = catalogue();
    change(&mut now);
    forgotten(&now, &catalogue())
}

#[test]
fn nothing_changed() {
    assert_eq!(after(|_| ()), Vec::<String>::new());
}

/// The same version of an extension is a package for each PHP line.
#[test]
fn an_extension_from_outside() {
    let redis = |release: u32| {
        after(|now| {
            let redis = now.extensions.get_mut("redis").expect("it is there");
            redis.configure.push("--disable-redis-session".to_owned());
            redis.outside.as_mut().expect("it is from outside").release = release;
        })
    };
    let said = redis(1);
    assert_eq!(said.len(), 8);
    assert_eq!(
        said[0],
        "xr-php83-redis on almalinux-10 changed, and its number is still 6.4.0-1: \
         raise its release"
    );
    assert_eq!(redis(2), Vec::<String>::new());
}

/// What comes with PHP has the number of PHP.
#[test]
fn an_extension_of_php() {
    let said = after(|now| {
        let gd = now.extensions.get_mut("gd").expect("it is there");
        gd.configure.push("--enable-gd-jis-conv".to_owned());
    });
    assert_eq!(said.len(), 8);
    assert!(
        said[2].starts_with("xr-php84 on almalinux-10 changed"),
        "{said:?}"
    );
}

#[test]
fn a_library() {
    let said = after(|now| {
        let library = now.libraries.get_mut("libsodium").expect("it is there");
        library.sha256 = "0".repeat(64);
    });
    assert_eq!(
        said,
        [
            "xr-lib-libsodium on almalinux-10 changed, and its number is still 1.0.22-1: \
             raise its release",
            "xr-lib-libsodium on almalinux-9 changed, and its number is still 1.0.22-1: \
             raise its release",
        ]
    );
}

/// What only the index says does not change a package.
#[test]
fn what_is_not_in_a_package() {
    let said = after(|now| {
        now.extensions.get_mut("gd").expect("it is there").default = false;
        now.extensions.remove("apcu");
    });
    assert_eq!(said, Vec::<String>::new());
}
