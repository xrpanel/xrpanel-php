//! The packages of the extensions, one for each recipe.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use xr_php::Catalogue;
use xr_php::spec::{contents, spec};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn catalogue() -> Catalogue {
    Catalogue::read(&repository().join("recipes")).expect("the recipes are read")
}

fn written(catalogue: &Catalogue) -> String {
    spec(
        catalogue,
        &catalogue.versions["8.4"],
        &catalogue.systems["almalinux-10"],
    )
}

/// The lines of a section of a package, `%package gd`, until the next one.
fn section<'a>(text: &'a str, title: &str) -> Vec<&'a str> {
    text.lines()
        .skip_while(|line| *line != title)
        .skip(1)
        .take_while(|line| !line.starts_with('%') || line.starts_with("%config"))
        .filter(|line| !line.is_empty())
        .collect()
}

/// This is what makes the package manager refuse any other PHP.
#[test]
fn each_one_asks_for_the_very_build_it_was_made_with() {
    let catalogue = catalogue();
    let text = written(&catalogue);
    let base = "Requires: xr-php84 = %{version}-%{release}";
    let with_php = catalogue
        .extensions_of("8.4")
        .filter(|extension| extension.outside.is_none());
    for extension in with_php {
        let package = section(&text, &format!("%package {}", extension.name));
        assert!(package.contains(&base), "{}", extension.name);
    }
    assert_eq!(
        section(&text, "%package mysqlnd")[1..],
        [base, "Requires: xr-php84-pdo = %{version}-%{release}"]
    );
}

#[test]
fn each_module_has_its_two_files() {
    let text = written(&catalogue());
    assert_eq!(
        section(&text, "%files mysqlnd"),
        [
            "%config(noreplace) /opt/xrpanel/php/84/etc/php.d/20-mysqlnd.ini",
            "/opt/xrpanel/php/84/lib/modules/mysqlnd.so",
            "%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-mysqli.ini",
            "/opt/xrpanel/php/84/lib/modules/mysqli.so",
            "%config(noreplace) /opt/xrpanel/php/84/etc/php.d/30-pdo_mysql.ini",
            "/opt/xrpanel/php/84/lib/modules/pdo_mysql.so",
        ]
    );
    for (line, file) in [
        ("'extension=gd'", "20-gd.ini"),
        ("'zend_extension=opcache'", "10-opcache.ini"),
    ] {
        let command: Vec<&str> = text
            .lines()
            .skip_while(|text| !text.contains(line))
            .take(2)
            .collect();
        assert!(
            command[1].ends_with(&format!("/etc/php.d/{file}")),
            "{command:?}"
        );
    }
}

/// By the name inside the library and a version not older than the one it was
/// compiled with: a fix in the library does not need a new PHP.
#[test]
fn what_uses_a_library_of_ours_asks_for_it() {
    let text = written(&catalogue());
    assert_eq!(
        section(&text, "%package gd")[2..],
        ["Requires: xr-lib-libavif(libavif.so.16) >= 1.4.2"]
    );
    assert_eq!(
        section(&text, "%package sodium")[2..],
        ["Requires: xr-lib-libsodium(libsodium.so.26) >= 1.0.22"]
    );
    assert!(text.contains(r#"case " gd.so sodium.so tidy.so " in"#));
}

/// tidy only takes a directory, with the lib64 of the system in it. The paths
/// in the Makefile are the real ones before what looks for them is written.
#[test]
fn tidy_is_told_where_our_library_is() {
    let text = written(&catalogue());
    assert!(text.contains("\nln -s /opt/xrpanel/php/lib xr-ours/lib64\n"));
    assert!(text.contains(" --with-tidy=shared,xr-ours"));
    let place = |what: &str| text.find(what).expect(what);
    let changed = place("s#-L[^ ]*/xr-ours/lib64( |$)#-L/opt/xrpanel/php/lib\\1#");
    assert!(changed < place("-Wl,-rpath,/opt/xrpanel/php/lib#"));
}

/// The tests of the packages read this, inside the containers.
#[test]
fn the_contents_say_what_php_shows() {
    let catalogue = catalogue();
    let text = contents(&catalogue, &catalogue.versions["8.4"]);
    let etc = "/opt/xrpanel/php/84/etc/php.d";
    let modules = "/opt/xrpanel/php/84/lib/modules";
    for expected in [
        format!(
            "gd||gd|{etc}/20-gd.ini {modules}/gd.so|xr-lib-libaom xr-lib-libavif|8.4.29|default"
        ),
        format!("opcache||zend_opcache|{etc}/10-opcache.ini {modules}/opcache.so||8.4.29|default"),
        format!(
            "redis|igbinary msgpack|redis|{etc}/50-redis.ini {modules}/redis.so||6.4.0|optional"
        ),
    ] {
        assert!(text.lines().any(|line| line == expected), "{expected}");
    }
    assert!(text.contains("mysqlnd|pdo|mysqlnd mysqli pdo_mysql|"));
}

/// Loading is not working: each extension has a test that uses it.
#[test]
fn each_one_has_a_test_that_uses_it() {
    let catalogue = catalogue();
    let expected: BTreeSet<String> = catalogue
        .extensions_of("8.4")
        .map(|extension| format!("{}.php", extension.name))
        .chain(["expect.php".to_owned()])
        .collect();
    let found: BTreeSet<String> = fs::read_dir(repository().join("tests/packages/extensions"))
        .expect("the directory is read")
        .map(|entry| entry.expect("the entry is read").file_name())
        .map(|name| name.into_string().expect("a plain name"))
        .filter(|name| !name.starts_with('.'))
        .collect();
    assert_eq!(expected, found);
}
