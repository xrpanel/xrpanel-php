//! The extensions that do not come with PHP have a spec of their own.

use std::path::Path;

use xr_php::Catalogue;
use xr_php::outside::{order, spec};
use xr_php::packages::packages;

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

fn names(catalogue: &Catalogue, line: &str) -> Vec<String> {
    order(catalogue, line)
        .into_iter()
        .map(|(extension, uses)| format!("{} {}", extension.name, uses.join(" ")))
        .collect()
}

/// A fix of PHP goes without them, and a fix of theirs without PHP.
#[test]
fn it_asks_for_the_api_and_not_for_the_build() {
    let catalogue = catalogue();
    for version in catalogue.versions.values() {
        for (extension, _) in order(&catalogue, &version.line) {
            let text = written(&catalogue, &extension.name, &version.line);
            let digits = version.line.replace('.', "");
            let api = format!("\nRequires: xr-php{digits}(api) = {}\n", version.api);
            assert!(text.contains(&api), "{text}");
            assert!(!text.contains(&format!("Requires: xr-php{digits} =")));
            assert!(!text.contains(&version.version), "{}", extension.name);
        }
    }
}

/// What one is compiled with comes before it.
#[test]
fn each_one_comes_after_the_ones_it_uses() {
    let mut catalogue = catalogue();
    assert_eq!(
        names(&catalogue, "8.4"),
        [
            "apcu ",
            "igbinary ",
            "imagick ",
            "ioncube ",
            "mongodb ",
            "msgpack ",
            "redis igbinary msgpack",
            "xdebug ",
            "memcached igbinary msgpack"
        ]
    );
    // The order of the names is not the reason.
    let last = catalogue
        .extensions
        .get_mut("apcu")
        .expect("it is there")
        .outside
        .as_mut()
        .expect("it is from outside");
    last.with.insert("msgpack".to_owned(), vec![]);
    assert_eq!(
        names(&catalogue, "8.4"),
        [
            "igbinary ",
            "imagick ",
            "ioncube ",
            "mongodb ",
            "msgpack ",
            "redis igbinary msgpack",
            "xdebug ",
            "apcu msgpack",
            "memcached igbinary msgpack"
        ]
    );
}

/// In a line without them, it is made without them.
#[test]
fn it_uses_only_what_the_line_has() {
    let catalogue = catalogue();
    let with = written(&catalogue, "redis", "8.4");
    assert!(with.contains("\n    --enable-redis-igbinary"));
    assert!(with.contains("\nRequires: xr-php84-igbinary >= 3.2.16\n"));
    let without = written(&catalogue, "redis", "8.6");
    assert!(without.contains("\n    --enable-redis-zstd"));
    assert!(!without.contains("igbinary") && !without.contains("msgpack"));
}

/// The headers are only for who compiles another one with them.
#[test]
fn the_headers_are_apart_and_only_when_somebody_uses_them() {
    let catalogue = catalogue();
    let lent = written(&catalogue, "igbinary", "8.4");
    assert!(lent.contains("\n%files devel\n/opt/xrpanel/php/84/include/php/ext/igbinary\n"));
    let kept = written(&catalogue, "apcu", "8.4");
    assert!(!kept.contains("%package devel"));
    assert!(kept.contains("\nrm -rf %{buildroot}/opt/xrpanel/php/84/include\n"));
}

#[test]
fn its_own_tests_run_but_the_ones_with_a_reason() {
    let catalogue = catalogue();
    let text = written(&catalogue, "igbinary", "8.4");
    let (_, check) = text.split_once("%check").expect("it checks");
    assert!(check.contains("\nrm tests/igbinary_009b_php8.phpt\n"));
    assert!(check.contains("make test TESTS="));
    assert!(!written(&catalogue, "redis", "8.4").contains("make test "));
}

#[test]
fn there_is_no_script_of_installation() {
    let text = written(&catalogue(), "redis", "8.4");
    for script in [
        "%pre\n",
        "%post\n",
        "%preun",
        "%postun",
        "%posttrans",
        "%trigger",
    ] {
        assert!(!text.contains(script), "{script}");
    }
}

#[test]
fn the_list_shows_their_own_version() {
    let catalogue = catalogue();
    let all = packages(
        &catalogue,
        &catalogue.versions["8.4"],
        &catalogue.systems["almalinux-9"],
    );
    let redis = all
        .iter()
        .find(|package| package.name == "xr-php84-redis")
        .expect("it is there");
    assert_eq!(redis.version, "6.4.0-1.el9");
    assert!(!redis.default);
    assert_eq!(
        redis.needs,
        ["xr-php84", "xr-php84-igbinary", "xr-php84-msgpack"]
    );
    assert!(all.iter().any(|package| {
        package.name == "xr-php84-igbinary-devel" && package.version == "3.2.16-1.el9"
    }));
}

/// It finds the library by itself, and asks for the package of ours: nobody in
/// the system answers for that name.
#[test]
fn one_that_uses_a_library_of_ours() {
    let catalogue = catalogue();
    let text = written(&catalogue, "memcached", "8.4");
    assert!(text.contains("\nRequires: xr-lib-libmemcached(libmemcached.so.11) >= 1.2.0\n"));
    assert!(text.contains("|libmemcached[.]so[.]11[(]"));
    assert!(text.contains(r#"{ print $2 }')" = "/opt/xrpanel/php/lib""#));
    let other = written(&catalogue, "redis", "8.4");
    assert!(!other.contains("xr-lib-"));
    assert!(other.contains(r#"{ print $2 }')" = """#));
}

/// The code of others inside them goes with its license too.
#[test]
fn the_licenses_that_are_not_in_a_file_of_the_source() {
    let catalogue = catalogue();
    let text = written(&catalogue, "mongodb", "8.4");
    assert!(text.contains("> xr-licenses/src-libmongoc-src-common-src-common-md5.c.txt\n"));
    assert!(text.contains("\ncat > xr-licenses/NOTICES << 'XR_NOTICES'\njsonsl"));
    assert!(!written(&catalogue, "redis", "8.4").contains("NOTICES"));
}

/// Who chooses the extensions of a server has to see it.
#[test]
fn one_that_is_not_for_production_is_marked() {
    let catalogue = catalogue();
    let version = &catalogue.versions["8.4"];
    let marked: Vec<String> = packages(&catalogue, version, &catalogue.systems["almalinux-10"])
        .into_iter()
        .filter(|package| package.development)
        .map(|package| package.name)
        .collect();
    assert_eq!(marked, ["xr-php84-xdebug"]);
    let marked: Vec<String> = xr_php::spec::contents(&catalogue, version)
        .lines()
        .filter(|line| line.ends_with("|development"))
        .map(str::to_owned)
        .collect();
    assert!(matches!(&marked[..], [line] if line.starts_with("xdebug|")));
}
