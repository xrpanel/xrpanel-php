//! Each rule refuses what it promises, and says it in the right file. Every
//! case starts from the real recipes, changes one thing, and expects exactly
//! the problems listed: one more, or one less, fails.

use std::fs;
use std::path::{Path, PathBuf};

use xr_php::{Catalogue, rules};

/// A copy of the recipes, to spoil.
struct Recipes(PathBuf);

impl Recipes {
    fn copy(name: &str) -> Self {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
        let to = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if to.exists() {
            fs::remove_dir_all(&to).expect("the old copy goes away");
        }
        copy_directory(&from, &to);
        Self(to)
    }

    fn write(&self, file: &str, text: &str) -> &Self {
        fs::write(self.0.join(file), text).expect("the file is written");
        self
    }

    /// Changes a text that has to be there once.
    fn change(&self, file: &str, from: &str, to: &str) -> &Self {
        let text = fs::read_to_string(self.0.join(file)).expect("the file is read");
        assert_eq!(text.matches(from).count(), 1, "{from:?} in {file}");
        self.write(file, &text.replace(from, to))
    }

    fn problems(&self) -> Vec<String> {
        let problems = match Catalogue::read(&self.0) {
            Ok(catalogue) => rules::check(&catalogue),
            Err(problems) => problems,
        };
        problems.iter().map(ToString::to_string).collect()
    }
}

fn copy_directory(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the directory is made");
    for entry in fs::read_dir(from).expect("the directory is read") {
        let entry = entry.expect("the entry is read");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_directory(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("the file is copied");
        }
    }
}

/// One change to one file, and everything it has to cause.
fn refuses(name: &str, file: &str, from: &str, to: &str, expected: &[&str]) {
    let recipes = Recipes::copy(name);
    recipes.change(file, from, to);
    assert_eq!(recipes.problems(), expected, "{name}");
}

/// The PHP lines there are.
const ALL: &str = r#""8.3", "8.4", "8.5", "8.6""#;

/// The recipe of an extension, for these PHP lines.
fn recipe(name: &str, option: &str, php: &str) -> String {
    format!(
        "name = \"{name}\"\nsummary = \"x\"\ngroup = \"development\"\ndefault = false\n\
         php = [{php}]\nconfigure = [\"{option}\"]\n\
         modules = [{{ name = \"{name}\", priority = 20 }}]\n[build]\nalmalinux = []\n"
    )
}

const PHP: &str = "versions/8.4.toml";
const GD: &str = "extensions/gd.toml";

#[test]
fn the_copy_is_good_before_it_is_spoiled() {
    assert_eq!(Recipes::copy("untouched").problems(), Vec::<String>::new());
}

#[test]
fn versions() {
    refuses(
        "line",
        PHP,
        r#"line = "8.4""#,
        r#"line = "8.5""#,
        &[
            "versions/8.4.toml: igbinary is not made for this line, and neither built_in nor \
             waiting has it",
            "versions/8.4.toml: line is 8.5, but the file is 8.4.toml",
            "versions/8.4.toml: opcache, one of the first twelve, is missing",
            "versions/8.4.toml: version \"8.4.29\" is not a stable version of the line 8.5",
        ],
    );
    refuses(
        "candidate",
        PHP,
        r#"version = "8.4.29""#,
        r#"version = "8.4.30RC1""#,
        &[
            "versions/8.4.toml: source is not https://www.php.net/distributions/php-8.4.30RC1.tar.xz",
            "versions/8.4.toml: version \"8.4.30RC1\" is not a stable version of the line 8.4",
        ],
    );
    for (name, unfinished) in [
        ("alpha", "8.4.0alpha1"),
        ("beta", "8.4.0beta3"),
        ("development", "8.4.30-dev"),
        ("no-last-number", "8.4"),
    ] {
        let recipes = Recipes::copy(name);
        // The address too: the only thing wrong is that it is not finished.
        recipes.change(PHP, "8.4.29\"", &format!("{unfinished}\""));
        recipes.change(PHP, "php-8.4.29.tar", &format!("php-{unfinished}.tar"));
        let expected = format!(
            "versions/8.4.toml: version {unfinished:?} is not a stable version of the line 8.4"
        );
        assert_eq!(recipes.problems(), [expected]);
    }
    refuses(
        "other-site",
        PHP,
        "https://www.php.net/distributions",
        "https://example.org/distributions",
        &["versions/8.4.toml: source is not https://www.php.net/distributions/php-8.4.29.tar.xz"],
    );
    refuses(
        "digest",
        PHP,
        r#"sha256 = "f9b"#,
        r#"sha256 = "F9B"#,
        &["versions/8.4.toml: sha256 is not 64 digits in small letters"],
    );
    refuses(
        "release",
        PHP,
        "release = 1",
        "release = 0",
        &["versions/8.4.toml: release starts at 1"],
    );
    refuses(
        "fingerprint",
        PHP,
        "AFD8691F",
        "AFD8 691F",
        &[
            "versions/8.4.toml: signed_by \"AFD8 691FDAEDF03BDF6E460563F15A9B715376CA\" is not a \
         fingerprint of 40 digits in capitals",
        ],
    );
    refuses(
        "dates",
        PHP,
        "2028-12-31",
        "2025-12-31",
        &["versions/8.4.toml: active_until is after security_until"],
    );
    refuses(
        "not-a-date",
        PHP,
        "2028-12-31",
        "2028-13-31",
        &["versions/8.4.toml: a date is not like 2026-12-31"],
    );
}

#[test]
fn an_extension_built_into_php_gets_no_package() {
    let built_in = "api = \"20240924\"\nbuilt_in = [\"opcache\"]";
    refuses(
        "built-in-twice",
        PHP,
        r#"api = "20240924""#,
        built_in,
        &[
            "versions/8.4.toml: opcache is built in, and extensions/opcache.toml still makes a package",
        ],
    );
    let unknown = "api = \"20240924\"\nbuilt_in = [\"nothing\"]";
    refuses(
        "built-in-unknown",
        PHP,
        r#"api = "20240924""#,
        unknown,
        &["versions/8.4.toml: built_in nothing has no recipe in extensions/"],
    );
}

const NEWEST: &str = "versions/8.6.toml";
const WAITING: &str = r#"waiting = ["igbinary", "#;

#[test]
fn an_extension_that_waits_for_its_author() {
    refuses(
        "waiting-forbidden",
        NEWEST,
        WAITING,
        r#"waiting = ["ffi", "igbinary", "#,
        &[
            "versions/8.6.toml: waiting ffi is forbidden: it calls functions of the system \
             directly, past the blocked functions",
        ],
    );
    refuses(
        "waiting-twice",
        NEWEST,
        WAITING,
        r#"waiting = ["igbinary", "igbinary", "#,
        &["versions/8.6.toml: waiting \"igbinary\" is not a name, or is repeated"],
    );
    refuses(
        "waiting-first-twelve",
        NEWEST,
        WAITING,
        r#"waiting = ["gd", "igbinary", "#,
        &[
            "versions/8.6.toml: gd is waiting, and extensions/gd.toml makes a package",
            "versions/8.6.toml: waiting gd is one of the first twelve",
        ],
    );
}

/// A recipe that forgets a line is noticed, unless the line says why.
#[test]
fn a_line_without_an_extension_says_why() {
    let recipes = Recipes::copy("forgotten");
    let lines = r#""8.3", "8.4", "8.5""#;
    let forgets = recipe("something", "--enable-something=shared", lines);
    recipes.write("extensions/something.toml", &forgets);
    let expected = "versions/8.6.toml: something is not made for this line, and neither built_in \
                    nor waiting has it";
    assert_eq!(recipes.problems(), [expected]);
    recipes.change(NEWEST, WAITING, r#"waiting = ["something", "igbinary", "#);
    assert_eq!(recipes.problems(), Vec::<String>::new());
}

const REDIS: &str = "extensions/redis.toml";

#[test]
fn an_extension_from_outside_has_its_own_rules() {
    let source = "https://pecl.php.net/get/redis-6.4.0.tgz";
    refuses(
        "unfinished-extension",
        REDIS,
        r#"version = "6.4.0""#,
        r#"version = "6.4.0RC3""#,
        &[
            "extensions/redis.toml: source is not https://pecl.php.net/get/redis-6.4.0RC3.tgz",
            "extensions/redis.toml: version \"6.4.0RC3\" is not a stable version",
        ],
    );
    refuses(
        "extension-of-a-mirror",
        REDIS,
        source,
        "https://example.com/redis-6.4.0.tgz",
        &["extensions/redis.toml: source is not https://pecl.php.net/get/redis-6.4.0.tgz"],
    );
    refuses(
        "loaded-too-early",
        REDIS,
        "priority = 50",
        "priority = 30",
        &[
            "extensions/redis.toml: 30-redis.ini is loaded before 40-igbinary.ini",
            "extensions/redis.toml: 30-redis.ini is loaded before 40-msgpack.ini",
        ],
    );
    refuses(
        "with-nobody",
        REDIS,
        "msgpack = [",
        "mspack = [",
        &["extensions/redis.toml: with mspack, which has no recipe"],
    );
    refuses(
        "with-one-of-php",
        REDIS,
        "msgpack = [",
        "gd = [",
        &["extensions/redis.toml: with gd, which comes with PHP"],
    );
    refuses(
        "outside-circle",
        "extensions/igbinary.toml",
        "[outside.without_tests]",
        "[outside.with]\nredis = []\n[outside.without_tests]",
        &[
            "extensions/igbinary.toml: 40-igbinary.ini is loaded before 50-redis.ini",
            "extensions/igbinary.toml: needs itself, directly or through others",
            "extensions/redis.toml: needs itself, directly or through others",
        ],
    );
    refuses(
        "test-without-a-reason",
        "extensions/igbinary.toml",
        "The test itself uses E_STRICT, that PHP 8.4 says is deprecated",
        "fails",
        &[
            "extensions/igbinary.toml: without_tests \"tests/igbinary_009b_php8.phpt\" is not a test \
             it runs, or has no reason",
        ],
    );
}

/// The ones that come with PHP ask for each other by the build of PHP, and one
/// from outside has another version.
#[test]
fn one_of_php_does_not_need_one_from_outside() {
    refuses(
        "needs-outside",
        "extensions/soap.toml",
        "[build]",
        "needs = [\"apcu\"]\n[build]",
        &["extensions/soap.toml: needs apcu, which does not come with PHP"],
    );
}

/// What a line gives to configure follows the same rules as everything else.
#[test]
fn an_option_of_one_line_that_is_not_one() {
    refuses(
        "bad-line-option",
        PHP,
        r#"configure = ["--with-openssl-argon2"]"#,
        r#"configure = ["with-openssl-argon2"]"#,
        &["versions/8.4.toml: option \"with-openssl-argon2\" is not a plain --option"],
    );
}

#[test]
fn a_name_that_is_not_the_one_of_the_file() {
    let recipes = Recipes::copy("wrong-name");
    recipes.change(GD, "name = \"gd\"\nsummary", "name = \"images\"\nsummary");
    assert_eq!(
        recipes.problems(),
        [
            "extensions/gd.toml: name is images, but the file is gd.toml",
            "versions/8.3.toml: gd, one of the first twelve, is missing",
            "versions/8.4.toml: gd, one of the first twelve, is missing",
            "versions/8.5.toml: gd, one of the first twelve, is missing",
            "versions/8.6.toml: gd, one of the first twelve, is missing",
        ]
    );
}

#[test]
fn a_php_line_that_does_not_exist() {
    refuses(
        "no-such-php",
        GD,
        r#"php = ["8.3", "8.4", "8.5", "8.6"]"#,
        r#"php = ["8.3", "8.4", "8.5", "8.6", "9.9"]"#,
        &["extensions/gd.toml: php 9.9 has no recipe in versions/"],
    );
}

#[test]
fn dependencies_that_are_missing() {
    refuses(
        "no-such-need",
        "extensions/mysqlnd.toml",
        r#"needs = ["pdo"]"#,
        r#"needs = ["pdq"]"#,
        &["extensions/mysqlnd.toml: needs pdq, which has no recipe"],
    );
    refuses(
        "no-such-library",
        "extensions/sodium.toml",
        r#"libraries = ["libsodium"]"#,
        r#"libraries = ["libsalt"]"#,
        &[
            "extensions/sodium.toml: uses the library libsalt, which has no recipe",
            "libraries/libsodium.toml: nothing uses it",
        ],
    );
}

#[test]
fn packages_that_need_each_other() {
    let recipes = Recipes::copy("circle");
    recipes.change(
        "extensions/pdo.toml",
        "default = true",
        "default = true\nneeds = [\"mysqlnd\"]",
    );
    assert_eq!(
        recipes.problems(),
        [
            "extensions/mysqlnd.toml: needs itself, directly or through others",
            "extensions/pdo.toml: needs itself, directly or through others",
        ]
    );
}

#[test]
fn the_dangerous_extensions_never_enter() {
    let recipes = Recipes::copy("ffi");
    recipes.write(
        "extensions/ffi.toml",
        &recipe("ffi", "--with-ffi=shared", ALL),
    );
    let why = "calls functions of the system directly, past the blocked functions";
    assert_eq!(
        recipes.problems(),
        [
            format!("extensions/ffi.toml: extension ffi is forbidden: it {why}"),
            format!("extensions/ffi.toml: module ffi is forbidden: it {why}"),
            "extensions/ffi.toml: option --with-ffi=shared is forbidden: it brings in ffi"
                .to_owned(),
        ]
    );

    // Under another name, with the module hidden in a package that is allowed.
    refuses(
        "hidden-ffi",
        GD,
        r#"{ name = "gd", priority = 20 }"#,
        r#"{ name = "gd", priority = 20 }, { name = "ffi", priority = 20 }"#,
        &[&format!(
            "extensions/gd.toml: module ffi is forbidden: it {why}"
        )],
    );
}

#[test]
fn pcntl_belongs_to_the_command_line_only() {
    let why = "starts and controls processes; it belongs to the command line only";
    let recipes = Recipes::copy("pcntl");
    recipes
        .change(
            "base.toml",
            r#"cli_only = ["pcntl", "readline"]"#,
            r#"cli_only = ["readline"]"#,
        )
        .change(
            "base.toml",
            "    \"phar\",\n",
            "    \"pcntl\",\n    \"phar\",\n",
        );
    assert_eq!(
        recipes.problems(),
        [format!("base.toml: module pcntl is forbidden: it {why}")]
    );
}

#[test]
fn a_module_in_two_packages() {
    refuses(
        "twice",
        GD,
        r#"{ name = "gd", priority = 20 }"#,
        r#"{ name = "gd", priority = 20 }, { name = "zip", priority = 20 }, { name = "curl", priority = 20 }"#,
        &[
            "extensions/gd.toml: module curl is already in the base",
            "extensions/zip.toml: module zip is already in gd",
        ],
    );
}

#[test]
fn options_that_are_not_plain() {
    refuses(
        "shell",
        GD,
        r#""--with-webp""#,
        r#""--with-webp; id""#,
        &["extensions/gd.toml: option \"--with-webp; id\" is not a plain --option"],
    );
    refuses(
        "substitution",
        GD,
        r#""--with-webp""#,
        r#""--with-webp=$(id)""#,
        &["extensions/gd.toml: option \"--with-webp=$(id)\" is not a plain --option"],
    );
    refuses(
        "path",
        "base.toml",
        r#""--with-zlib""#,
        r#""--prefix=/usr""#,
        &["base.toml: option --prefix=/usr is forbidden: it is decided by the layout"],
    );
    refuses(
        "repeated",
        GD,
        r#""--with-webp""#,
        r#""--with-jpeg""#,
        &["extensions/gd.toml: option --with-jpeg is repeated"],
    );
}

/// What the panel counts on: no site loads an extension by itself.
#[test]
fn enable_dl_stays_off() {
    let refusal =
        "base.toml: ini has to say enable_dl = \"Off\": no site loads an extension by itself";
    refuses(
        "dl-on",
        "base.toml",
        "enable_dl = \"Off\"",
        "enable_dl = \"On\"",
        &[refusal],
    );
    refuses(
        "dl-gone",
        "base.toml",
        "enable_dl = \"Off\"\n",
        "",
        &[refusal],
    );
}

#[test]
fn settings_that_are_not_plain() {
    refuses(
        "ini",
        "base.toml",
        "enable_dl = \"Off\"\n",
        "enable_dl = \"Off\"\nmemory_limit = \"1/; id\"\n",
        &["base.toml: ini \"memory_limit\" = \"1/; id\" is not a plain setting"],
    );
}

#[test]
fn a_license_and_the_modules_of_php_itself() {
    refuses(
        "license",
        PHP,
        "license = \"PHP-3.01 AND",
        "license = \"PHP-3.01; AND",
        &["versions/8.4.toml: license is not an SPDX expression"],
    );
    refuses(
        "always",
        PHP,
        "always = [\"core\",",
        "always = [\"curl\", \"core\",",
        &["versions/8.4.toml: module curl is in always and in base.toml"],
    );
}

#[test]
fn build_dependencies() {
    refuses(
        "family",
        GD,
        "almalinux = [",
        "ubuntu = [",
        &[
            "extensions/gd.toml: build has a list for ubuntu, which is not in systems/",
            "extensions/gd.toml: build has no list for almalinux",
        ],
    );
    refuses(
        "package",
        GD,
        r#""libpng-devel""#,
        r#""-y --nogpgcheck""#,
        &["extensions/gd.toml: build package \"-y --nogpgcheck\" is not a package name"],
    );
}

#[test]
fn priorities() {
    refuses(
        "priority",
        GD,
        "priority = 20",
        "priority = 5",
        &["extensions/gd.toml: the priority of gd is not between 10 and 99"],
    );
}

/// The whole family, and not only one file: everything else stays coherent.
#[test]
fn a_family_nothing_knows() {
    let recipes = Recipes::copy("unknown-family");
    for release in ["9", "10"] {
        let file = format!("systems/almalinux-{release}.toml");
        recipes
            .change(
                &file,
                &format!("id = \"almalinux-{release}\""),
                &format!("id = \"beos-{release}\""),
            )
            .change(&file, "family = \"almalinux\"", "family = \"beos\"");
        fs::rename(
            recipes.0.join(&file),
            recipes.0.join(format!("systems/beos-{release}.toml")),
        )
        .expect("the file changes its name");
    }
    for directory in ["", "extensions", "libraries"] {
        for entry in fs::read_dir(recipes.0.join(directory)).expect("the directory is read") {
            let path = entry.expect("the entry is read").path();
            if path.is_file() {
                let text = fs::read_to_string(&path).expect("the file is read");
                fs::write(&path, text.replace("almalinux = [", "beos = [")).expect("it is written");
            }
        }
    }
    assert_eq!(
        recipes.problems(),
        [
            "systems/beos-10.toml: nothing knows how to prepare the family beos",
            "systems/beos-9.toml: nothing knows how to prepare the family beos",
        ]
    );
}

#[test]
fn images_are_pinned() {
    let file = "systems/almalinux-10.toml";
    let digest = "@sha256:677055c28c1b3f2d31f7f83e0d7be802519b9632ce1362a2bf2f0070c176c8fd";
    refuses(
        "loose-image",
        file,
        digest,
        ":10",
        &["systems/almalinux-10.toml: build_image is not pinned by its digest"],
    );
}

#[test]
fn a_typing_mistake_is_not_ignored() {
    let recipes = Recipes::copy("typo");
    recipes.change(GD, "default = true", "defualt = true");
    let problems = recipes.problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("extensions/gd.toml: "),
        "{problems:?}"
    );
    assert!(
        problems[0].contains("unknown field `defualt`"),
        "{problems:?}"
    );
}

#[test]
fn every_file_that_cannot_be_read_is_said() {
    let recipes = Recipes::copy("unreadable");
    recipes
        .write(GD, "name = ")
        .write("extensions/notes.txt", "")
        .write("extensions/.DS_Store", "");
    let problems = recipes.problems();
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(
        problems[0].starts_with("extensions/gd.toml: "),
        "{problems:?}"
    );
    assert_eq!(problems[1], "extensions/notes.txt: is not a .toml file");
}

/// Both go into the file `rpmbuild` reads, where `%` starts a command.
#[test]
fn what_an_extension_says_of_itself_is_plain() {
    refuses(
        "summary",
        GD,
        "summary = \"Images\"",
        "summary = \"Images %(id)\"",
        &["extensions/gd.toml: summary is not one line of plain text"],
    );
    refuses(
        "shown",
        GD,
        "priority = 20",
        "priority = 20, shown = \"GD Library\"",
        &[
            "extensions/gd.toml: module \"GD Library\" is not in small letters, digits and underscores",
        ],
    );
}

#[test]
fn a_library_that_is_not_well_described() {
    let aom = "libraries/libaom.toml";
    refuses(
        "soname",
        aom,
        "libaom.so.3",
        "libaom.so",
        &["libraries/libaom.toml: soname \"libaom.so\" is not lib<name>.so.<number>"],
    );
    refuses(
        "library-option",
        aom,
        "-DENABLE_DOCS=OFF",
        "-DENABLE_DOCS=$(id)",
        &[
            "libraries/libaom.toml: option \"-DENABLE_DOCS=$(id)\" is not a plain --option or -Doption",
        ],
    );
    refuses(
        "license-file",
        aom,
        "\"PATENTS\"",
        "\"../PATENTS\"",
        &[
            "libraries/libaom.toml: license file \"../PATENTS\" is not a plain path inside the source",
        ],
    );
    refuses(
        "library-circle",
        aom,
        "tool = \"cmake\"",
        "tool = \"cmake\"\nneeds = [\"libavif\"]",
        &[
            "libraries/libaom.toml: needs itself, directly or through others",
            "libraries/libavif.toml: needs itself, directly or through others",
        ],
    );
}

/// Their authors turn these on, so the recipe has to say no.
#[test]
fn a_part_that_loads_what_a_site_says() {
    refuses(
        "mongodb-encryption",
        "extensions/mongodb.toml",
        "--with-mongodb-client-side-encryption=no",
        "--with-mongodb-client-side-encryption=yes",
        &[
            "extensions/mongodb.toml: --with-mongodb-client-side-encryption=no is missing",
            "extensions/mongodb.toml: option --with-mongodb-client-side-encryption=yes is \
             forbidden: it loads a library, or starts a program, from wherever the site says",
        ],
    );
    refuses(
        "memcached-sasl",
        "extensions/memcached.toml",
        "--enable-memcached-sasl=no",
        "--enable-memcached-sasl",
        &[
            "extensions/memcached.toml: --enable-memcached-sasl=no is missing",
            "extensions/memcached.toml: option --enable-memcached-sasl is forbidden: it loads \
             libraries from the directory an environment variable says",
        ],
    );
    let recipes = Recipes::copy("parts-turned-off");
    for (file, option) in [
        ("mongodb", "--with-mongodb-client-side-encryption=no"),
        ("mongodb", "--with-mongodb-sasl=no"),
        ("memcached", "--enable-memcached-sasl=no"),
    ] {
        recipes.change(
            &format!("extensions/{file}.toml"),
            &format!("    \"{option}\",\n"),
            "",
        );
    }
    assert_eq!(
        recipes.problems(),
        [
            "extensions/memcached.toml: --enable-memcached-sasl=no is missing",
            "extensions/mongodb.toml: --with-mongodb-client-side-encryption=no is missing",
            "extensions/mongodb.toml: --with-mongodb-sasl=no is missing",
        ]
    );
}

#[test]
fn one_that_is_not_for_production() {
    refuses(
        "development-by-default",
        "extensions/xdebug.toml",
        "default = false",
        "default = true",
        &["extensions/xdebug.toml: is not for production, and cannot be there by default"],
    );
    refuses(
        "with-development",
        "extensions/redis.toml",
        "msgpack = [",
        "xdebug = [",
        &[
            "extensions/redis.toml: 50-redis.ini is loaded before 90-xdebug.ini",
            "extensions/redis.toml: with xdebug, which is not for production",
        ],
    );
}

/// Without the option, the policy would come from a file that a variable of the
/// site chooses.
#[test]
fn a_policy_that_is_not_inside() {
    refuses(
        "policy-outside",
        "libraries/imagemagick.toml",
        "    \"--enable-zero-configuration\",\n",
        "",
        &["libraries/imagemagick.toml: policy and --enable-zero-configuration go together"],
    );
    refuses(
        "policy-broken",
        "libraries/imagemagick.toml",
        "</policymap>\n",
        "",
        &["libraries/imagemagick.toml: policy is not a <policymap>"],
    );
}

const IONCUBE: &str = "extensions/ioncube.toml";

/// Nobody can read what is inside: one comes ready only if we chose it, and as
/// its author gave it.
#[test]
fn one_that_comes_ready() {
    refuses(
        "ready-from-another-place",
        IONCUBE,
        "https://downloads.ioncube.com/loader_downloads/",
        "https://example.org/",
        &[
            "extensions/ioncube.toml: source is not https://downloads.ioncube.com/\
             loader_downloads/ioncube_loaders_lin_x86-64_15.5.1.tar.gz",
        ],
    );
    // The address without a version changes what it gives when a new one comes.
    refuses(
        "ready-without-version",
        IONCUBE,
        "_15.5.1.tar.gz",
        ".tar.gz",
        &[
            "extensions/ioncube.toml: source is not https://downloads.ioncube.com/\
             loader_downloads/ioncube_loaders_lin_x86-64_15.5.1.tar.gz",
        ],
    );
    refuses(
        "ready-by-default",
        IONCUBE,
        "default = false",
        "default = true",
        &[
            "extensions/ioncube.toml: comes ready, and nobody can read its code: it cannot be \
             there by default",
        ],
    );
    refuses(
        "ready-and-compiled",
        IONCUBE,
        "configure = []",
        "configure = [\"--with-ioncube\"]",
        &["extensions/ioncube.toml: comes ready: it has one module, and nothing to compile"],
    );
    refuses(
        "ready-after-opcache",
        IONCUBE,
        "priority = 5",
        "priority = 11",
        &["extensions/ioncube.toml: the priority of ioncube is not between 1 and 9"],
    );
    refuses(
        "ready-of-another-line",
        IONCUBE,
        "\"ioncube_loader_lin_8.4.so\"",
        "\"ioncube_loader_lin_8.3.so\"",
        &[
            "extensions/ioncube.toml: prebuilt \"ioncube_loader_lin_8.3.so\" is not the module \
             of PHP 8.4",
        ],
    );
    refuses(
        "ready-without-a-line",
        IONCUBE,
        "\"8.5\" = \"ioncube_loader_lin_8.5.so\"\n",
        "",
        &["extensions/ioncube.toml: prebuilt does not have the same PHP lines as php"],
    );
    refuses(
        "two-names-and-one-list",
        GD,
        "priority = 20",
        "priority = 20, shown_as_zend = \"images\"",
        &["extensions/gd.toml: gd is not a Zend extension, and has no other name"],
    );
    let recipes = Recipes::copy("ready-and-not-chosen");
    let apcu = "extensions/apcu.toml";
    let text = fs::read_to_string(recipes.0.join(apcu)).expect("the file is read");
    let ready = "\n[outside.prebuilt]\n\"8.3\" = \"apcu_8.3.so\"\n\"8.4\" = \"apcu_8.4.so\"\n\
                 \"8.5\" = \"apcu_8.5.so\"\n\"8.6\" = \"apcu_8.6.so\"\n";
    recipes.write(apcu, &format!("{text}{ready}"));
    let problems = recipes.problems();
    assert!(
        problems.contains(
            &"extensions/apcu.toml: apcu is not one of the few that may come ready".to_owned()
        ),
        "{problems:?}"
    );
}
