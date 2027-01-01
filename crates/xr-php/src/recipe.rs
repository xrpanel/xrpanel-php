//! The recipes as they are written. A field nobody knows is an error: a typing
//! mistake must not turn into an option that is silently ignored.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// `base.toml`: what every PHP version has, always installed.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Base {
    /// Options of `configure`.
    pub configure: Vec<String>,
    /// The modules the command line and the FPM must both show.
    pub modules: Vec<String>,
    /// The modules only the command line has.
    pub cli_only: Vec<String>,
    /// Settings of `php.ini` that are not the ones PHP recommends for
    /// production.
    pub ini: BTreeMap<String, String>,
    /// What PHP uses of the system and `rpm` cannot find by reading the
    /// programs, for each system family.
    pub requires: BTreeMap<String, Vec<String>>,
    /// What `devel` needs to compile an extension, for each system family.
    pub devel: BTreeMap<String, Vec<String>>,
    /// The compiler and the programs every build uses, for each system family.
    pub tools: BTreeMap<String, Vec<String>>,
    /// What has to be installed to compile it, for each system family.
    pub build: BTreeMap<String, Vec<String>>,
}

/// `versions/<line>.toml`: one PHP line, at one exact version.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    /// The line, `8.4`.
    pub line: String,
    /// The exact version, `8.4.29`.
    pub version: String,
    /// The number of the package, from 1. It goes up when the same PHP
    /// version is packed again, and back to 1 with a new version.
    pub release: u32,
    /// The source, at php.net.
    pub source: String,
    /// The SHA-256 of the source.
    pub sha256: String,
    /// The fingerprints of the release managers who may sign it.
    pub signed_by: Vec<String>,
    /// The API number of the extensions.
    pub api: String,
    /// The licenses of the code in the source, as an SPDX expression.
    pub license: String,
    /// The options of `configure` that not every line has.
    #[serde(default)]
    pub configure: Vec<String>,
    /// The modules that are PHP itself: nothing turns them on or off.
    pub always: Vec<String>,
    /// The last day of bug fixes, `2026-12-31`.
    pub active_until: String,
    /// The last day of security fixes.
    pub security_until: String,
    /// Extensions that are part of PHP itself in this line: they get no
    /// package of their own.
    #[serde(default)]
    pub built_in: Vec<String>,
    /// Extensions we offer, or will, and that this line does not have because
    /// their authors have no stable version for it.
    #[serde(default)]
    pub waiting: Vec<String>,
}

/// `extensions/<name>.toml`: one package of extensions.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extension {
    /// The name of the package, `gd`.
    pub name: String,
    /// One line about it.
    pub summary: String,
    /// The group it is shown in.
    pub group: Group,
    /// Is it installed unless someone says otherwise?
    pub default: bool,
    /// Is it for a server with sites, or only for who is writing one?
    #[serde(default = "yes")]
    pub for_production: bool,
    /// The PHP lines that have it.
    pub php: Vec<String>,
    /// Options of `configure`.
    pub configure: Vec<String>,
    /// The modules inside, in any order.
    pub modules: Vec<Module>,
    /// Other extension packages it needs.
    #[serde(default)]
    pub needs: Vec<String>,
    /// Libraries of ours it needs.
    #[serde(default)]
    pub libraries: Vec<String>,
    /// What has to be installed to compile it, for each system family.
    pub build: BTreeMap<String, Vec<String>>,
    /// Where it comes from, when it does not come with PHP.
    #[serde(default)]
    pub outside: Option<Outside>,
}

fn yes() -> bool {
    true
}

/// An extension that does not come with PHP: it has a version of its own.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outside {
    /// The exact version, `6.4.0`.
    pub version: String,
    /// The number of the package, from 1.
    pub release: u32,
    /// The source, at pecl.php.net, or what its author made, in `prebuilt`.
    pub source: String,
    /// The SHA-256 of the source.
    pub sha256: String,
    /// The license, as an SPDX expression.
    pub license: String,
    /// The texts of the license, inside the source.
    pub license_files: Vec<String>,
    /// Code of others inside it, whose license is only at the top of the file.
    #[serde(default)]
    pub license_headers: Vec<String>,
    /// The licenses of others that the source should bring, and does not.
    #[serde(default)]
    pub notices: String,
    /// Where its security fixes are announced.
    pub advisories: String,
    /// Can its own tests run with nothing but PHP?
    pub tests: bool,
    /// The ones that do not run, and why it is not a defect.
    #[serde(default)]
    pub without_tests: BTreeMap<String, String>,
    /// Extensions it uses in the PHP lines that have them, and the options of
    /// `configure` for that.
    #[serde(default)]
    pub with: BTreeMap<String, Vec<String>>,
    /// The module of each PHP line inside `source`, when its author does not
    /// give the code: nothing is compiled, and not one byte of it changes.
    #[serde(default)]
    pub prebuilt: BTreeMap<String, String>,
}

/// The groups of extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    /// Speed.
    Cache,
    /// Databases.
    Database,
    /// Images.
    Images,
    /// Text and languages.
    Text,
    /// XML and services.
    Xml,
    /// Files.
    Files,
    /// Numbers.
    Math,
    /// Cryptography.
    Security,
    /// Other servers.
    Network,
    /// For developers.
    Development,
}

/// One module of an extension package.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    /// The name of the module, which is the name of its `.so`.
    pub name: String,
    /// The order it is loaded in: the number that starts its `.ini`. Below 10 is
    /// what PHP has to load before everything.
    pub priority: u8,
    /// Is it a Zend extension?
    #[serde(default)]
    pub zend: bool,
    /// The name PHP shows, in small letters and with `_` for a space, when it
    /// is not the one of the `.so`.
    #[serde(default)]
    pub shown: Option<String>,
    /// The name in the list of Zend extensions, in the same way, when it is not
    /// the same.
    #[serde(default)]
    pub shown_as_zend: Option<String>,
}

impl Module {
    /// The file that turns it on, `20-gd.ini`. PHP reads them in order.
    #[must_use]
    pub fn ini(&self) -> String {
        format!("{:02}-{}.ini", self.priority, self.name)
    }

    /// The line inside that file.
    #[must_use]
    pub fn directive(&self) -> String {
        let kind = if self.zend {
            "zend_extension"
        } else {
            "extension"
        };
        format!("{kind}={}", self.name)
    }

    /// The name in the list of modules, or the two, when the other list has
    /// another one.
    #[must_use]
    pub fn shown(&self) -> String {
        let name = self.shown.as_deref().unwrap_or(&self.name);
        match &self.shown_as_zend {
            None => name.to_owned(),
            Some(other) => format!("{name} {other}"),
        }
    }
}

/// `libraries/<name>.toml`: a library the base system does not have.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    /// The name, `libsodium`.
    pub name: String,
    /// One line saying what it is.
    pub summary: String,
    /// The exact version.
    pub version: String,
    /// The number of the package, from 1.
    pub release: u32,
    /// The source.
    pub source: String,
    /// The SHA-256 of the source.
    pub sha256: String,
    /// The license, as an SPDX expression.
    pub license: String,
    /// The texts of the license, inside the source.
    pub license_files: Vec<String>,
    /// The licenses of others that the source only has among its code.
    #[serde(default)]
    pub notices: String,
    /// Where its security fixes are announced.
    pub advisories: String,
    /// What it is compiled with.
    pub tool: Tool,
    /// The options for that tool.
    pub configure: Vec<String>,
    /// The directory inside the source, when it is not `<name>-<version>`.
    #[serde(default)]
    pub directory: Option<String>,
    /// Does it run its own tests? Only with `autotools`.
    #[serde(default = "yes")]
    pub tests: bool,
    /// What `ImageMagick` accepts, in its own language: it goes inside the
    /// library.
    #[serde(default)]
    pub policy: String,
    /// Other libraries of ours it needs.
    #[serde(default)]
    pub needs: Vec<String>,
    /// The names programs look for, `libsodium.so.26`. The number changes when
    /// what was compiled with the old one no longer works.
    pub sonames: Vec<String>,
    /// What has to be installed to compile it, for each system family.
    pub build: BTreeMap<String, Vec<String>>,
}

/// What a library is compiled with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tool {
    /// `./configure`, `make`, and `make check`.
    Autotools,
    /// `cmake`.
    Cmake,
}

impl Library {
    /// The version as `rpm` writes it, where a hyphen ends the version.
    #[must_use]
    pub fn package_version(&self) -> String {
        self.version.replace('-', ".")
    }
}

/// `systems/<id>.toml`: a system we make packages for.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct System {
    /// The name, `almalinux-10`.
    pub id: String,
    /// The family, which decides the names of the build dependencies.
    pub family: String,
    /// The major release, `10`.
    pub release: String,
    /// The mark in the version of the packages, `el10`.
    pub tag: String,
    /// The architecture of the packages.
    pub arch: String,
    /// The oldest processor the packages run on, as the compiler names it.
    pub processor: String,
    /// Where the libraries of the system are, `lib64`.
    pub libdir: String,
    /// The image the packages are compiled in, with its digest.
    pub build_image: String,
    /// The platform to ask for when pulling that image.
    pub build_platform: String,
    /// The image the packages are tested in, with its digest: the system the
    /// servers have.
    pub test_image: String,
}
