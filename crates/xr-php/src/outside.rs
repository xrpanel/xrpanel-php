//! The extensions that do not come with PHP: one spec for each.
//!
//! Such an extension has an author, a version and fixes of its own. Its package
//! asks for the API of the PHP line, and not for the very build of PHP: a fix
//! in one of them, or in PHP, does not make the other be compiled again.

use crate::catalogue::Catalogue;
use crate::layout::{LIBRARIES, Layout};
use crate::library;
use crate::prebuilt;
use crate::recipe::{Extension, Library, Module, Outside, System, Version};
use crate::spec::{compiler_options, extension_ini, fill, join, module_files};

const OUTSIDE: &str = include_str!("spec/outside.spec.in");

/// The extensions of a PHP line that come from outside, each one after the ones
/// it uses, and with the names of those: the order to compile them in.
#[must_use]
pub fn order<'a>(catalogue: &'a Catalogue, line: &'a str) -> Vec<(&'a Extension, Vec<&'a str>)> {
    let mut left: Vec<&Extension> = catalogue
        .extensions_of(line)
        .filter(|extension| extension.outside.is_some())
        .collect();
    let mut order: Vec<(&Extension, Vec<&str>)> = Vec::new();
    while !left.is_empty() {
        let before = left.len();
        left.retain(|extension| {
            let uses = catalogue.uses(extension, line);
            let ready = uses
                .iter()
                .all(|name| order.iter().any(|(done, _)| done.name == *name));
            if ready {
                order.push((extension, uses));
            }
            !ready
        });
        // The rules refuse two that need each other.
        if left.len() == before {
            break;
        }
    }
    order
}

/// The package with the headers of an extension, only where another one is
/// compiled with them: what goes before `%prep`, and its files.
fn devel(
    catalogue: &Catalogue,
    extension: &Extension,
    layout: &Layout,
    line: &str,
) -> (String, String) {
    let name = &extension.name;
    if !catalogue.lends_headers(name) {
        return (String::new(), String::new());
    }
    (
        format!(
            "\n%package devel\nSummary: The headers of {name}, for PHP {line}\n\
             Requires: {} = %{{version}}-%{{release}}\n\n\
             %description devel\nTo compile the extensions that use {name}, for PHP {line}.\n",
            layout.extension_package(name),
        ),
        format!(
            "\n%files devel\n{}/include/php/ext/{name}\n",
            layout.prefix()
        ),
    )
}

/// The options that load the modules of these extensions.
fn load<'a>(extensions: impl Iterator<Item = &'a Extension>) -> String {
    let modules = extensions.flat_map(|extension| &extension.modules);
    join(
        modules.map(|module| format!("-d {}", module.directive())),
        " ",
    )
}

/// The commands that keep the licenses the source does not have in a file.
fn other_licenses(outside: &Outside) -> String {
    let headers = outside.license_headers.iter().map(|path| {
        let name = path.replace('/', "-");
        // What comes before the first line of the program, and there is some.
        format!(
            "sed -n '/^#/q;p' {path} > xr-licenses/{name}.txt\n\
             grep -qi copyright xr-licenses/{name}.txt\n"
        )
    });
    let mut text = join(headers, "");
    text.push_str(&library::notices(&outside.notices));
    text
}

/// The commands that run the tests its authors wrote.
fn own_tests(outside: &Outside) -> String {
    if !outside.tests {
        return "# Its own tests need more than PHP. Ours use it: tests/packages/extensions."
            .to_owned();
    }
    let without = outside
        .without_tests
        .iter()
        .map(|(test, why)| format!("# {why}.\nrm {test}\n"));
    format!(
        "{}NO_INTERACTION=1 REPORT_EXIT_STATUS=1 \\\n    \
         make test TESTS=\"--offline --show-diff --no-color\"",
        join(without, "")
    )
}

/// The spec of an extension from outside, for a PHP line on a system.
#[must_use]
pub fn spec(
    catalogue: &Catalogue,
    extension: &Extension,
    outside: &Outside,
    version: &Version,
    system: &System,
) -> String {
    if let Some(module) = outside.prebuilt.get(&version.line) {
        return prebuilt::spec(extension, outside, module, version, system);
    }
    let layout = Layout::new(&version.line);
    let line = version.line.as_str();
    let uses: Vec<&Extension> = catalogue
        .uses(extension, line)
        .into_iter()
        .map(|name| &catalogue.extensions[name])
        .collect();
    let libraries: Vec<&Library> = extension
        .libraries
        .iter()
        .filter_map(|name| catalogue.libraries.get(name))
        .collect();
    let requires: Vec<String> = uses
        .iter()
        .filter_map(|used| Some((&used.name, used.outside.as_ref()?)))
        .map(|(name, from)| {
            let package = layout.extension_package(name);
            format!("Requires: {package} >= {}\n", from.version)
        })
        .chain(libraries.iter().map(|library| library::requires(library)))
        .collect();
    let options = extension
        .configure
        .iter()
        .chain(
            outside
                .with
                .iter()
                .filter(|(name, _)| uses.iter().any(|used| used.name == **name))
                .flat_map(|(_, options)| options),
        )
        .map(|option| format!(" \\\n    {option}"));
    let (devel, devel_files) = devel(catalogue, extension, &layout, line);
    fill(
        OUTSIDE,
        &[
            ("package", &layout.extension_package(&extension.name)),
            ("name", &extension.name),
            ("summary", &extension.summary),
            ("line", line),
            ("version", &outside.version),
            ("release", &format!("{}.{}", outside.release, system.tag)),
            ("license", &outside.license),
            ("license_files", &outside.license_files.join(" ")),
            ("licenses", &other_licenses(outside)),
            ("libraries", LIBRARIES),
            ("not_asked", &library::not_asked(&libraries)),
            ("rpath", if libraries.is_empty() { "" } else { LIBRARIES }),
            ("advisories", &outside.advisories),
            ("source", &outside.source),
            ("base", &layout.base_package()),
            ("api", &version.api),
            ("requires", &requires.concat()),
            ("devel", &devel),
            ("devel_files", &devel_files),
            (
                "headers",
                &if devel_files.is_empty() {
                    format!("rm -rf %{{buildroot}}{}/include", layout.prefix())
                } else {
                    "# The headers stay: another extension is compiled with them.".to_owned()
                },
            ),
            ("prefix", &layout.prefix()),
            ("ini_directory", &layout.ini_directory()),
            ("modules_directory", &layout.modules()),
            ("cflags", &compiler_options(system)),
            ("configure", &join(options, "")),
            (
                "ini",
                &join(
                    extension
                        .modules
                        .iter()
                        .map(|module| extension_ini(&layout, extension, module)),
                    "\n",
                ),
            ),
            ("load_used", &load(uses.iter().copied())),
            ("load", &load([extension].into_iter())),
            (
                "modules",
                &join(extension.modules.iter().map(Module::shown), " "),
            ),
            ("tests", &own_tests(outside)),
            ("files", &module_files(&layout, extension)),
        ],
    )
}
