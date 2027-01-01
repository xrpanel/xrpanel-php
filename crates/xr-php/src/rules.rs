//! What every recipe has to follow. All the problems come out together, each
//! with its file: whoever changes a recipe fixes everything in one go.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogue::Catalogue;
use crate::containerfile;
use crate::forbidden;
use crate::prebuilt;
use crate::problem::Problem;
use crate::recipe::{Base, Extension, Library, Outside, System, Version};

/// What the panel installs today with every PHP version. Each PHP line has to
/// offer them all: in the base, as a package, or as part of PHP itself.
pub const FIRST_TWELVE: [&str; 12] = [
    "opcache", "mysqlnd", "pdo", "gd", "intl", "mbstring", "xml", "zip", "curl", "bcmath", "soap",
    "sodium",
];

/// Everything wrong with the recipes, in the order of the files. Empty when
/// they are good.
#[must_use]
pub fn check(catalogue: &Catalogue) -> Vec<Problem> {
    let mut found = Found::default();
    let families: BTreeSet<&str> = catalogue
        .systems
        .values()
        .map(|system| system.family.as_str())
        .collect();

    check_base(&mut found.of("base.toml"), &catalogue.base, &families);
    for (stem, version) in &catalogue.versions {
        check_version(
            &mut found.of(&format!("versions/{stem}.toml")),
            stem,
            version,
            catalogue,
        );
    }
    for (stem, extension) in &catalogue.extensions {
        let file = format!("extensions/{stem}.toml");
        check_extension(&mut found.of(&file), stem, extension, catalogue, &families);
    }
    for (stem, library) in &catalogue.libraries {
        check_library(
            &mut found.of(&format!("libraries/{stem}.toml")),
            stem,
            library,
            catalogue,
            &families,
        );
    }
    for (stem, system) in &catalogue.systems {
        check_system(&mut found.of(&format!("systems/{stem}.toml")), stem, system);
    }
    check_modules(&mut found, catalogue);
    check_circles(&mut found, catalogue);

    found.0.sort();
    found.0.dedup();
    found.0
}

/// The problems found so far.
#[derive(Default)]
struct Found(Vec<Problem>);

impl Found {
    fn of(&mut self, file: &str) -> InFile<'_> {
        InFile {
            found: self,
            file: file.to_owned(),
        }
    }
}

/// The problems of one file.
struct InFile<'a> {
    found: &'a mut Found,
    file: String,
}

impl InFile<'_> {
    fn problem(&mut self, message: impl Into<String>) {
        self.found.0.push(Problem::new(&self.file, message));
    }

    fn require(&mut self, good: bool, message: impl FnOnce() -> String) {
        if !good {
            self.problem(message());
        }
    }
}

fn check_base(file: &mut InFile<'_>, base: &Base, families: &BTreeSet<&str>) {
    check_options(file, &base.configure);
    check_build(file, "tools", &base.tools, families);
    check_build(file, "build", &base.build, families);
    check_build(file, "devel", &base.devel, families);
    check_build(file, "requires", &base.requires, families);
    check_ini(file, &base.ini);
    file.require(!base.modules.is_empty(), || "modules is empty".to_owned());
    for module in &base.modules {
        check_module_name(file, module);
        if let Some(why) = forbidden::module(module) {
            file.problem(format!("module {module} is forbidden: it {why}"));
        }
        file.require(!base.cli_only.contains(module), || {
            format!("module {module} is in modules and in cli_only")
        });
    }
    for module in &base.cli_only {
        check_module_name(file, module);
        // pcntl is what cli_only exists for; the others are for nobody.
        if module != "pcntl"
            && let Some(why) = forbidden::module(module)
        {
            file.problem(format!("module {module} is forbidden: it {why}"));
        }
    }
}

fn check_version(file: &mut InFile<'_>, stem: &str, version: &Version, catalogue: &Catalogue) {
    let line = &version.line;
    file.require(stem == line, || {
        format!("line is {line}, but the file is {stem}.toml")
    });
    file.require(is_numbers(line, 2), || {
        format!("line {line:?} is not like 8.4")
    });
    file.require(
        is_numbers(&version.version, 3) && version.version.starts_with(&format!("{line}.")),
        || {
            format!(
                "version {:?} is not a stable version of the line {line}",
                version.version
            )
        },
    );
    let expected = format!(
        "https://www.php.net/distributions/php-{}.tar.xz",
        version.version
    );
    file.require(version.source == expected, || {
        format!("source is not {expected}")
    });
    check_sha256(file, &version.sha256);
    file.require(version.release >= 1, || "release starts at 1".to_owned());
    file.require(is_digits(&version.api, 8), || {
        format!("api {:?} is not a date", version.api)
    });

    file.require(is_license(&version.license), || {
        "license is not an SPDX expression".to_owned()
    });
    check_options(file, &version.configure);
    file.require(!version.always.is_empty(), || "always is empty".to_owned());
    for module in &version.always {
        check_module_name(file, module);
        let elsewhere = catalogue
            .base
            .modules
            .iter()
            .chain(&catalogue.base.cli_only);
        file.require(!elsewhere.into_iter().any(|other| other == module), || {
            format!("module {module} is in always and in base.toml")
        });
    }

    file.require(!version.signed_by.is_empty(), || {
        "signed_by is empty".to_owned()
    });
    for fingerprint in &version.signed_by {
        file.require(
            fingerprint.len() == 40
                && fingerprint
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)),
            || format!("signed_by {fingerprint:?} is not a fingerprint of 40 digits in capitals"),
        );
    }

    let dates_are_good = is_date(&version.active_until) && is_date(&version.security_until);
    file.require(dates_are_good, || {
        "a date is not like 2026-12-31".to_owned()
    });
    // Written year first, the order of the text is the order of the dates.
    file.require(
        !dates_are_good || version.active_until <= version.security_until,
        || "active_until is after security_until".to_owned(),
    );

    for name in &version.built_in {
        match catalogue.extensions.get(name) {
            None => file.problem(format!("built_in {name} has no recipe in extensions/")),
            Some(extension) => file.require(!extension.php.contains(line), || {
                format!("{name} is built in, and extensions/{name}.toml still makes a package")
            }),
        }
    }
    check_waiting(file, version, catalogue);
    for name in FIRST_TWELVE {
        let offered = catalogue.base.modules.iter().any(|module| module == name)
            || version.built_in.iter().any(|built_in| built_in == name)
            || catalogue
                .extensions_of(line)
                .any(|extension| extension.name == name);
        file.require(offered, || {
            format!("{name}, one of the first twelve, is missing")
        });
    }
}

fn check_extension(
    file: &mut InFile<'_>,
    stem: &str,
    extension: &Extension,
    catalogue: &Catalogue,
    families: &BTreeSet<&str>,
) {
    let name = &extension.name;
    file.require(stem == name, || {
        format!("name is {name}, but the file is {stem}.toml")
    });
    file.require(is_name(name), || {
        format!("name {name:?} is not in small letters, digits and underscores")
    });
    // xr-php84-devel is the package to compile extensions.
    file.require(name != "devel", || "the name devel is taken".to_owned());
    check_summary(file, &extension.summary);
    if let Some(why) = forbidden::module(name) {
        file.problem(format!("extension {name} is forbidden: it {why}"));
    }
    check_options(file, &extension.configure);
    check_build(file, "build", &extension.build, families);

    file.require(!extension.modules.is_empty(), || {
        "modules is empty".to_owned()
    });
    for module in &extension.modules {
        check_module_name(file, &module.name);
        for shown in module.shown.iter().chain(&module.shown_as_zend) {
            check_module_name(file, shown);
        }
        file.require(module.zend || module.shown_as_zend.is_none(), || {
            format!(
                "{} is not a Zend extension, and has no other name",
                module.name
            )
        });
        if let Some(why) = forbidden::module(&module.name) {
            file.problem(format!("module {} is forbidden: it {why}", module.name));
        }
        // What has to be before everything has the numbers below 10 for itself.
        let ready = extension
            .outside
            .as_ref()
            .is_some_and(|outside| !outside.prebuilt.is_empty());
        let (first, last) = if ready { (1, 9) } else { (10, 99) };
        file.require((first..=last).contains(&module.priority), || {
            format!(
                "the priority of {} is not between {first} and {last}",
                module.name
            )
        });
    }

    file.require(extension.for_production || !extension.default, || {
        "is not for production, and cannot be there by default".to_owned()
    });
    file.require(!extension.php.is_empty(), || "php is empty".to_owned());
    for line in &extension.php {
        file.require(catalogue.versions.contains_key(line), || {
            format!("php {line} has no recipe in versions/")
        });
    }
    for need in &extension.needs {
        match catalogue.extensions.get(need) {
            None => file.problem(format!("needs {need}, which has no recipe")),
            Some(needed) => {
                for line in extension
                    .php
                    .iter()
                    .filter(|line| !needed.php.contains(line))
                {
                    file.problem(format!("needs {need}, which PHP {line} does not have"));
                }
            }
        }
    }
    for library in &extension.libraries {
        file.require(catalogue.libraries.contains_key(library), || {
            format!("uses the library {library}, which has no recipe")
        });
    }
    if let Some(outside) = &extension.outside {
        check_outside(file, extension, outside, catalogue);
    } else {
        for need in &extension.needs {
            let outside = catalogue
                .extensions
                .get(need)
                .is_some_and(|needed| needed.outside.is_some());
            // They ask for each other by the build of PHP.
            file.require(!outside, || {
                format!("needs {need}, which does not come with PHP")
            });
        }
    }
}

/// What an extension that does not come with PHP says of itself.
fn check_outside(
    file: &mut InFile<'_>,
    extension: &Extension,
    outside: &Outside,
    catalogue: &Catalogue,
) {
    let name = &extension.name;
    for option in forbidden::turned_off(name) {
        file.require(extension.configure.contains(&option), || {
            format!("{option} is missing")
        });
    }
    let stable = is_numbers(&outside.version, 3) || is_numbers(&outside.version, 4);
    file.require(stable, || {
        format!("version {:?} is not a stable version", outside.version)
    });
    let expected = if outside.prebuilt.is_empty() {
        format!("https://pecl.php.net/get/{name}-{}.tgz", outside.version)
    } else {
        check_prebuilt(file, extension, outside);
        // One that may not come ready is a problem already.
        prebuilt::address(name, &outside.version).unwrap_or_else(|| outside.source.clone())
    };
    file.require(outside.source == expected, || {
        format!("source is not {expected}")
    });
    check_sha256(file, &outside.sha256);
    file.require(outside.release >= 1, || "release starts at 1".to_owned());
    file.require(is_license(&outside.license), || {
        "license is not an SPDX expression".to_owned()
    });
    check_license_files(file, &outside.license_files);
    if !outside.license_headers.is_empty() {
        check_license_files(file, &outside.license_headers);
    }
    check_notices(file, &outside.notices);
    file.require(is_https(&outside.advisories), || {
        "advisories is not an https address".to_owned()
    });
    file.require(extension.needs.is_empty(), || {
        "comes from outside: the others it uses go in with".to_owned()
    });
    file.require(!FIRST_TWELVE.contains(&name.as_str()), || {
        "one of the first twelve comes with PHP".to_owned()
    });
    for (test, why) in &outside.without_tests {
        let name = test
            .strip_prefix("tests/")
            .and_then(|name| name.strip_suffix(".phpt"));
        let path = is_plain(test) && name.is_some_and(|name| !name.is_empty());
        file.require(
            outside.tests
                && path
                && why.len() >= 10
                && !why.contains(|c: char| c.is_control() || "%@".contains(c)),
            || format!("without_tests {test:?} is not a test it runs, or has no reason"),
        );
    }
    for (other, options) in &outside.with {
        check_options(file, options);
        match catalogue.extensions.get(other) {
            None => file.problem(format!("with {other}, which has no recipe")),
            Some(used) => file.require(used.outside.is_some(), || {
                format!("with {other}, which comes with PHP")
            }),
        }
        let for_production = catalogue
            .extensions
            .get(other)
            .is_none_or(|used| used.for_production);
        file.require(for_production || !extension.for_production, || {
            format!("with {other}, which is not for production")
        });
    }
    check_loading_order(file, extension, catalogue);
}

/// What we do not compile has nothing of ours: no option, no library, no code.
fn check_prebuilt(file: &mut InFile<'_>, extension: &Extension, outside: &Outside) {
    let name = &extension.name;
    file.require(prebuilt::address(name, "").is_some(), || {
        format!("{name} is not one of the few that may come ready")
    });
    file.require(
        extension.modules.len() == 1
            && extension.configure.is_empty()
            && extension.libraries.is_empty()
            && extension.build.values().all(Vec::is_empty)
            && outside.with.is_empty()
            && outside.license_headers.is_empty()
            && outside.notices.is_empty()
            && !outside.tests,
        || "comes ready: it has one module, and nothing to compile".to_owned(),
    );
    file.require(!extension.default, || {
        "comes ready, and nobody can read its code: it cannot be there by default".to_owned()
    });
    file.require(outside.prebuilt.keys().eq(&extension.php), || {
        "prebuilt does not have the same PHP lines as php".to_owned()
    });
    for (line, module) in &outside.prebuilt {
        let good = module.ends_with(&format!("_{line}.so"))
            && is_plain(module)
            && !module.contains('/')
            && !module.starts_with('-');
        file.require(good, || {
            format!("prebuilt {module:?} is not the module of PHP {line}")
        });
    }
}

/// PHP reads the files in the order of their names, and a module that uses
/// another one loads only after it. For the ones that come with PHP, the build
/// loads them all with their files, and stops if one is too early.
fn check_loading_order(file: &mut InFile<'_>, extension: &Extension, catalogue: &Catalogue) {
    let with = extension
        .outside
        .iter()
        .flat_map(|outside| outside.with.keys());
    let used = extension
        .needs
        .iter()
        .chain(with)
        .filter_map(|name| catalogue.extensions.get(name))
        .flat_map(|used| &used.modules);
    for before in used {
        for module in &extension.modules {
            file.require(before.ini() < module.ini(), || {
                format!("{} is loaded before {}", module.ini(), before.ini())
            });
        }
    }
}

/// Without that option, `ImageMagick` reads its policy from a file, and an
/// environment variable says where else to look.
fn check_policy(file: &mut InFile<'_>, library: &Library) {
    let inside = library
        .configure
        .contains(&"--enable-zero-configuration".to_owned());
    let policy = library.policy.trim();
    file.require(inside != policy.is_empty(), || {
        "policy and --enable-zero-configuration go together".to_owned()
    });
    let good = policy.is_empty()
        || (policy.starts_with("<policymap>")
            && policy.ends_with("</policymap>")
            && !policy.contains('%')
            && !policy.contains("XR_POLICY"));
    file.require(good, || "policy is not a <policymap>".to_owned());
}

/// It goes into the spec, between two marks.
fn check_notices(file: &mut InFile<'_>, notices: &str) {
    let plain = !notices.contains('%') && !notices.contains("XR_NOTICES");
    file.require(plain, || "notices is not plain text".to_owned());
}

fn check_license_files(file: &mut InFile<'_>, paths: &[String]) {
    file.require(!paths.is_empty(), || "license_files is empty".to_owned());
    for path in paths {
        file.require(is_plain(path) && !path.starts_with(['/', '-', '.']), || {
            format!("license file {path:?} is not a plain path inside the source")
        });
    }
}

fn check_library(
    file: &mut InFile<'_>,
    stem: &str,
    library: &Library,
    catalogue: &Catalogue,
    families: &BTreeSet<&str>,
) {
    let name = &library.name;
    file.require(stem == name, || {
        format!("name is {name}, but the file is {stem}.toml")
    });
    // The name of its source, and some have a hyphen.
    file.require(is_name(&name.replace('-', "_")), || {
        format!("name {name:?} is not in small letters, digits, hyphens and underscores")
    });
    file.require(
        !library.version.is_empty() && library.source.contains(&library.version),
        || "the version is not in the address of the source".to_owned(),
    );
    file.require(is_https(&library.source), || {
        "source is not an https address".to_owned()
    });
    file.require(is_https(&library.advisories), || {
        "advisories is not an https address".to_owned()
    });
    check_sha256(file, &library.sha256);
    file.require(library.release >= 1, || "release starts at 1".to_owned());
    file.require(is_license(&library.license), || {
        "license is not an SPDX expression".to_owned()
    });
    check_summary(file, &library.summary);
    check_build(file, "build", &library.build, families);
    for option in &library.configure {
        let good = (option.starts_with("--") || option.starts_with("-D")) && is_plain(option);
        file.require(good, || {
            format!("option {option:?} is not a plain --option or -Doption")
        });
    }
    file.require(!library.sonames.is_empty(), || {
        "sonames is empty".to_owned()
    });
    for soname in &library.sonames {
        let good = soname.starts_with("lib")
            && is_plain(soname)
            && soname.split_once(".so.").is_some_and(|(_, number)| {
                !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
            });
        file.require(good, || {
            format!("soname {soname:?} is not lib<name>.so.<number>")
        });
    }
    check_license_files(file, &library.license_files);
    check_notices(file, &library.notices);
    let directory = library.directory.as_deref().unwrap_or("good");
    file.require(is_plain(directory) && !directory.contains('/'), || {
        format!("directory {directory:?} is not the name of a directory")
    });
    check_policy(file, library);
    for need in &library.needs {
        file.require(catalogue.libraries.contains_key(need), || {
            format!("needs {need}, which has no recipe")
        });
    }
    let used = catalogue
        .extensions
        .values()
        .map(|extension| &extension.libraries)
        .chain(catalogue.libraries.values().map(|library| &library.needs))
        .any(|names| names.contains(name));
    file.require(used, || "nothing uses it".to_owned());
}

/// It goes into the spec, where `%` starts a command.
fn check_summary(file: &mut InFile<'_>, summary: &str) {
    file.require(!summary.trim().is_empty(), || "summary is empty".to_owned());
    file.require(
        !summary.contains(|c: char| c.is_control() || "%@|".contains(c)),
        || "summary is not one line of plain text".to_owned(),
    );
}

/// Letters, digits and signs that mean nothing to a shell.
fn is_plain(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"-_=,./+".contains(&b))
}

fn check_system(file: &mut InFile<'_>, stem: &str, system: &System) {
    let id = &system.id;
    file.require(stem == id, || {
        format!("id is {id}, but the file is {stem}.toml")
    });
    file.require(
        *id == format!("{}-{}", system.family, system.release),
        || "id is not the family and the release".to_owned(),
    );
    for (field, value) in [
        ("tag", &system.tag),
        ("arch", &system.arch),
        ("processor", &system.processor),
        ("libdir", &system.libdir),
        ("build_platform", &system.build_platform),
    ] {
        let good = !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_/".contains(&b));
        file.require(good, || format!("{field} {value:?} is not a plain word"));
    }
    file.require(containerfile::knows(&system.family), || {
        format!("nothing knows how to prepare the family {}", system.family)
    });
    for (field, image) in [
        ("build_image", &system.build_image),
        ("test_image", &system.test_image),
    ] {
        let pinned = image
            .split_once("@sha256:")
            .is_some_and(|(_, digest)| is_sha256(digest));
        file.require(pinned, || format!("{field} is not pinned by its digest"));
    }
}

/// A module belongs to one place only: two packages with the same `.so` could
/// not be installed together.
fn check_modules(found: &mut Found, catalogue: &Catalogue) {
    let mut owners: BTreeMap<&str, &str> = catalogue
        .base
        .modules
        .iter()
        .chain(&catalogue.base.cli_only)
        .map(|module| (module.as_str(), "the base"))
        .collect();
    for (stem, extension) in &catalogue.extensions {
        for module in &extension.modules {
            if let Some(owner) = owners.insert(&module.name, stem) {
                found
                    .of(&format!("extensions/{stem}.toml"))
                    .problem(format!("module {} is already in {owner}", module.name));
            }
        }
    }
}

/// Packages that need each other, in a circle, could never be installed.
fn check_circles(found: &mut Found, catalogue: &Catalogue) {
    let all: BTreeMap<&str, Vec<String>> = catalogue
        .extensions
        .iter()
        .map(|(name, extension)| {
            let with = extension
                .outside
                .iter()
                .flat_map(|outside| outside.with.keys());
            let uses = extension.needs.iter().chain(with).cloned().collect();
            (name.as_str(), uses)
        })
        .collect();
    let extensions = all
        .iter()
        .map(|(name, uses)| (*name, uses.as_slice()))
        .collect();
    let libraries = catalogue
        .libraries
        .iter()
        .map(|(name, library)| (name.as_str(), library.needs.as_slice()))
        .collect();
    for (kind, needs) in [("extensions", extensions), ("libraries", libraries)] {
        for stem in in_circles(&needs) {
            found
                .of(&format!("{kind}/{stem}.toml"))
                .problem("needs itself, directly or through others");
        }
    }
}

/// The ones that are reached again by following what they need.
fn in_circles<'a>(needs: &BTreeMap<&'a str, &'a [String]>) -> Vec<&'a str> {
    let mut circles = Vec::new();
    for stem in needs.keys().copied() {
        let mut seen = BTreeSet::new();
        let mut waiting = vec![stem];
        while let Some(name) = waiting.pop() {
            for need in needs.get(name).copied().unwrap_or_default() {
                if seen.insert(need.as_str()) {
                    waiting.push(need);
                }
            }
        }
        if seen.contains(stem) {
            circles.push(stem);
        }
    }
    circles
}

/// An extension a line does not have is never a surprise: its recipe has the
/// line, or the line says why not.
fn check_waiting(file: &mut InFile<'_>, version: &Version, catalogue: &Catalogue) {
    let line = &version.line;
    let mut seen = BTreeSet::new();
    for name in &version.waiting {
        file.require(is_name(name) && seen.insert(name), || {
            format!("waiting {name:?} is not a name, or is repeated")
        });
        if let Some(why) = forbidden::module(name) {
            file.problem(format!("waiting {name} is forbidden: it {why}"));
        }
        file.require(!FIRST_TWELVE.contains(&name.as_str()), || {
            format!("waiting {name} is one of the first twelve")
        });
        let made = catalogue
            .extensions
            .get(name)
            .is_some_and(|extension| extension.php.contains(line));
        file.require(!made, || {
            format!("{name} is waiting, and extensions/{name}.toml makes a package")
        });
    }
    for (name, extension) in &catalogue.extensions {
        let explained = extension.php.contains(line)
            || version.built_in.contains(name)
            || version.waiting.contains(name)
            // These have a rule of their own.
            || FIRST_TWELVE.contains(&name.as_str());
        file.require(explained, || {
            format!("{name} is not made for this line, and neither built_in nor waiting has it")
        });
    }
}

fn check_options(file: &mut InFile<'_>, options: &[String]) {
    let mut seen = BTreeSet::new();
    for option in options {
        // The options reach a shell: nothing in them may mean anything there.
        file.require(option.starts_with("--") && is_plain(option), || {
            format!("option {option:?} is not a plain --option")
        });
        if let Some(why) = forbidden::option(option) {
            file.problem(format!("option {option} is forbidden: it {why}"));
        }
        file.require(seen.insert(option), || {
            format!("option {option} is repeated")
        });
    }
}

fn check_build(
    file: &mut InFile<'_>,
    field: &str,
    lists: &BTreeMap<String, Vec<String>>,
    families: &BTreeSet<&str>,
) {
    for family in families {
        file.require(lists.contains_key(*family), || {
            format!("{field} has no list for {family}")
        });
    }
    for (family, packages) in lists {
        file.require(families.contains(family.as_str()), || {
            format!("{field} has a list for {family}, which is not in systems/")
        });
        for package in packages {
            let good = package.starts_with(|c: char| c.is_ascii_alphanumeric())
                && package
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b));
            file.require(good, || {
                format!("{field} package {package:?} is not a package name")
            });
        }
    }
}

/// The settings end up in a file and in a command that changes it.
fn check_ini(file: &mut InFile<'_>, ini: &BTreeMap<String, String>) {
    let small = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.".contains(&b);
    for (setting, value) in ini {
        let good = setting.starts_with(|c: char| c.is_ascii_lowercase())
            && setting.bytes().all(small)
            && !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
        file.require(good, || {
            format!("ini {setting:?} = {value:?} is not a plain setting")
        });
    }
    file.require(
        ini.get("enable_dl").is_some_and(|value| value == "Off"),
        || "ini has to say enable_dl = \"Off\": no site loads an extension by itself".to_owned(),
    );
}

fn check_module_name(file: &mut InFile<'_>, name: &str) {
    file.require(is_name(name), || {
        format!("module {name:?} is not in small letters, digits and underscores")
    });
}

fn check_sha256(file: &mut InFile<'_>, digest: &str) {
    file.require(is_sha256(digest), || {
        "sha256 is not 64 digits in small letters".to_owned()
    });
}

fn is_sha256(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_https(address: &str) -> bool {
    address.starts_with("https://") && !address.contains(char::is_whitespace)
}

fn is_license(license: &str) -> bool {
    license.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '(')
        && license
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+() ".contains(&b))
}

fn is_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// `8.4` is two numbers and `8.4.29` is three; `8.6.0RC1` is neither.
fn is_numbers(text: &str, count: usize) -> bool {
    text.split('.').count() == count
        && text
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

fn is_digits(text: &str, count: usize) -> bool {
    text.len() == count && text.bytes().all(|b| b.is_ascii_digit())
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts[..] else {
        return false;
    };
    is_digits(year, 4)
        && is_digits(month, 2)
        && is_digits(day, 2)
        && ("01"..="12").contains(&month)
        && ("01"..="31").contains(&day)
}
