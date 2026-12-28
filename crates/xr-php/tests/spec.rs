//! The file `rpmbuild` reads is written from the recipes.

use std::path::Path;

use xr_php::Catalogue;
use xr_php::spec::spec;

fn catalogue() -> Catalogue {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
    Catalogue::read(&directory).expect("the recipes are read")
}

fn written(catalogue: &Catalogue) -> String {
    spec(
        catalogue,
        &catalogue.versions["8.4"],
        &catalogue.systems["almalinux-10"],
    )
}

fn lines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

#[test]
fn it_says_what_the_recipe_says() {
    let catalogue = catalogue();
    let version = &catalogue.versions["8.4"];
    let text = written(&catalogue);
    let lines = lines(&text);
    for expected in [
        "Name: xr-php84".to_owned(),
        format!("Version: {}", version.version),
        format!("Release: {}.el10", version.release),
        format!("License: {}", version.license),
        format!("Source0: {}", version.source),
        format!("Provides: xr-php84(api) = {}", version.api),
        "Requires: xr-php84 = %{version}-%{release}".to_owned(),
        "    --prefix=/opt/xrpanel/php/84 \\".to_owned(),
        "    --with-libdir=lib64 \\".to_owned(),
        "%config(noreplace) /opt/xrpanel/php/84/etc/php.ini".to_owned(),
    ] {
        assert!(lines.contains(&expected.as_str()), "{expected}");
    }
    assert!(text.contains("-march=x86-64-v2 "), "the oldest processor");
    for option in &catalogue.base.configure {
        assert!(
            lines
                .iter()
                .any(|line| line.trim_end_matches(" \\").trim() == option),
            "{option}"
        );
    }
    for package in &catalogue.base.devel["almalinux"] {
        assert!(
            lines.contains(&format!("Requires: {package}").as_str()),
            "{package}"
        );
    }
}

/// Installing, updating or removing a package never touches a service: that is
/// the promise to whoever uses them.
#[test]
fn there_is_no_script_of_installation() {
    let text = written(&catalogue());
    let allowed = [
        "%prep",
        "%build",
        "%install",
        "%check",
        "%files",
        "%package",
        "%description",
    ];
    let words = text
        .lines()
        .filter_map(|line| line.split_whitespace().next());
    for section in words.filter(|word| ["%p", "%t", "%f", "%v"].iter().any(|p| word.starts_with(p)))
    {
        assert!(allowed.contains(&section), "{section}");
    }
    assert!(!text.contains("systemctl"));
    assert!(!text.contains("/usr/lib/systemd"));
}

/// The build itself refuses a module too many or too few, and pcntl in the FPM.
#[test]
fn the_modules_are_checked_by_the_build() {
    let text = written(&catalogue());
    let expected = |file: &str| {
        text.lines()
            .find(|line| line.starts_with("echo '") && line.ends_with(file))
            .unwrap_or_else(|| panic!("{file}"))
            .to_owned()
    };
    let cli = expected("cli.expected");
    let fpm = expected("fpm.expected");
    assert!(cli.contains(" pcntl ") && cli.contains("'core "), "{cli}");
    assert!(!fpm.contains("pcntl") && !fpm.contains("readline"), "{fpm}");
    assert!(fpm.contains(" cgi-fcgi' "), "{fpm}");
    for name in ["curl", "exif", "ftp", "posix", "session"] {
        assert!(
            cli.contains(&format!(" {name} ")) && fpm.contains(&format!(" {name} ")),
            "{name}"
        );
    }
}

/// The character sets that are not in the C library: rpm cannot know PHP uses
/// them, and it is the PHP of a site that needs them, not only the compiler.
#[test]
fn the_base_package_requires_what_rpm_does_not_see() {
    let catalogue = catalogue();
    for system in catalogue.systems.values() {
        for version in catalogue.versions.values() {
            let text = spec(&catalogue, version, system);
            let (base, _) = text.split_once("%package devel").expect("it has devel");
            assert!(base.contains("\nRequires: glibc-gconv-extra\n"), "{base}");
        }
    }
}

/// An option that not every line has reaches only the lines that say it, and one
/// that PHP does not know stops the build.
#[test]
fn a_line_has_options_of_its_own() {
    let catalogue = catalogue();
    let system = &catalogue.systems["almalinux-10"];
    let of = |line: &str| spec(&catalogue, &catalogue.versions[line], system);
    let argon2 = "    --with-openssl-argon2 \\\n";
    assert!(!of("8.3").contains(argon2));
    assert!(of("8.4").contains(argon2) && of("8.5").contains(argon2));
    assert!(of("8.5").contains("unrecognized options"));
}

/// From 8.5 on, opcache is PHP itself: no package, no file, and always there.
#[test]
fn opcache_inside_php() {
    let catalogue = catalogue();
    let system = &catalogue.systems["almalinux-10"];
    let of = |line: &str| spec(&catalogue, &catalogue.versions[line], system);
    assert!(of("8.4").contains("%package opcache\n"));
    let text = of("8.5");
    assert!(!text.contains("%package opcache") && !text.contains("opcache.so"));
    assert!(!text.contains("--enable-opcache"));
    let expected = |file: &str| {
        text.lines()
            .any(|line| line.contains(" zend_opcache ") && line.ends_with(file))
    };
    assert!(expected("cli.expected") && expected("fpm.expected"));
}

#[test]
fn each_system_gets_its_own() {
    let catalogue = catalogue();
    let version = &catalogue.versions["8.4"];
    let nine = spec(&catalogue, version, &catalogue.systems["almalinux-9"]);
    assert!(nine.contains("Release: 1.el9\n"));
    assert!(nine.contains("PHP_BUILD_SYSTEM=\"almalinux-9\""));
}
