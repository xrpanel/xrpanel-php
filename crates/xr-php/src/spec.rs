//! The file `rpmbuild` reads, written from the recipes. The commands are in
//! `spec/base.spec.in`; here are the words that change.

use std::collections::BTreeMap;

use crate::catalogue::Catalogue;
use crate::layout::{HEADERS, LIBRARIES, Layout, library_package};
use crate::library;
use crate::recipe::{Extension, Module, System, Version};

/// The file, with `@words@` in the places of what comes from the recipes.
const BASE: &str = include_str!("spec/base.spec.in");

/// The options of the compiler, after the processor. The usual protections of
/// a server program, and no debug information.
const PROTECTIONS: &str = "-mtune=generic -fstack-protector-strong -fstack-clash-protection \
                           -fcf-protection -Wp,-U_FORTIFY_SOURCE,-D_FORTIFY_SOURCE=2";

/// The options of the compiler for a system.
#[must_use]
pub fn compiler_options(system: &System) -> String {
    format!("-O2 -march={} {PROTECTIONS}", system.processor)
}

/// What is inside each extension package, for the tests of the packages: one
/// line each, with the name, the other extensions it asks for, the modules as
/// PHP shows them, the files, the packages of our libraries it takes along, the
/// version, and if it is there by default, optional, or for development.
#[must_use]
pub fn contents(catalogue: &Catalogue, version: &Version) -> String {
    let layout = Layout::new(&version.line);
    catalogue
        .extensions_of(&version.line)
        .map(|extension| {
            let shown: Vec<String> = extension.modules.iter().map(Module::shown).collect();
            let files: Vec<String> = extension
                .modules
                .iter()
                .flat_map(|module| files(&layout, module))
                .collect();
            let libraries: Vec<String> = catalogue
                .with_needs(&extension.libraries)
                .iter()
                .map(|library| library_package(&library.name))
                .collect();
            format!(
                "{}|{}|{}|{}|{}|{}|{}\n",
                extension.name,
                catalogue.uses(extension, &version.line).join(" "),
                shown.join(" "),
                files.join(" "),
                libraries.join(" "),
                extension
                    .outside
                    .as_ref()
                    .map_or(&version.version, |outside| &outside.version),
                match (extension.for_production, extension.default) {
                    (false, _) => "development",
                    (true, true) => "default",
                    (true, false) => "optional",
                },
            )
        })
        .collect::<Vec<_>>()
        .concat()
}

/// The two files of a module: the one that turns it on, and itself.
fn files(layout: &Layout, module: &Module) -> [String; 2] {
    [
        format!("{}/{}", layout.ini_directory(), module.ini()),
        format!("{}/{}.so", layout.modules(), module.name),
    ]
}

/// The package of an extension. It asks for the very build of PHP it was
/// compiled with, so the package manager refuses any other.
fn extension_package(
    catalogue: &Catalogue,
    layout: &Layout,
    line: &str,
    extension: &Extension,
) -> String {
    let Extension { name, summary, .. } = extension;
    let needs: Vec<String> = std::iter::once(layout.base_package())
        .chain(
            extension
                .needs
                .iter()
                .map(|need| layout.extension_package(need)),
        )
        .map(|package| format!("Requires: {package} = %{{version}}-%{{release}}\n"))
        .chain(
            extension
                .libraries
                .iter()
                .filter_map(|name| catalogue.libraries.get(name))
                .map(library::requires),
        )
        .collect();
    format!(
        "%package {name}\nSummary: {summary}, for PHP {line}\n{}\n\
         %description {name}\n{summary}, for PHP {line}.\n\
         Removing the package turns it off.\n",
        needs.concat()
    )
}

/// The commands that write the file that turns a module on.
pub(crate) fn extension_ini(layout: &Layout, extension: &Extension, module: &Module) -> String {
    format!(
        "printf '%%s\\n' '; From the package {}: removing it turns this off.' '{}' \\\n    \
         > %{{buildroot}}{}/{}",
        layout.extension_package(&extension.name),
        module.directive(),
        layout.ini_directory(),
        module.ini(),
    )
}

/// The files of the modules of an extension, as the spec lists them.
pub(crate) fn module_files(layout: &Layout, extension: &Extension) -> String {
    let files: Vec<String> = extension
        .modules
        .iter()
        .map(|module| {
            let [ini, library] = files(layout, module);
            format!("%config(noreplace) {ini}\n{library}\n")
        })
        .collect();
    files.concat()
}

/// The files of the package of an extension.
fn extension_files(layout: &Layout, extension: &Extension) -> String {
    format!(
        "%files {}\n{}",
        extension.name,
        module_files(layout, extension)
    )
}

/// The extensions that come with PHP. The others have a spec of their own.
fn with_php<'a>(catalogue: &'a Catalogue, line: &'a str) -> impl Iterator<Item = &'a Extension> {
    catalogue
        .extensions_of(line)
        .filter(|extension| extension.outside.is_none())
}

/// The spec of a PHP line on a system: the base package, `devel` and the
/// extensions.
#[must_use]
pub fn spec(catalogue: &Catalogue, version: &Version, system: &System) -> String {
    let base = &catalogue.base;
    let layout = Layout::new(&version.line);
    let extensions: Vec<&Extension> = with_php(catalogue, &version.line).collect();
    let modules = || {
        extensions.iter().flat_map(|extension| {
            extension
                .modules
                .iter()
                .map(move |module| (*extension, module))
        })
    };
    let requires = |lists: &BTreeMap<String, Vec<String>>| {
        let lines: Vec<String> = lists
            .get(&system.family)
            .into_iter()
            .flatten()
            .map(|package| format!("Requires: {package}\n"))
            .collect();
        lines.concat()
    };
    let fpm: Vec<&str> = version
        .always
        .iter()
        .chain(&base.modules)
        .map(String::as_str)
        .collect();
    let cli: Vec<&str> = fpm
        .iter()
        .copied()
        .chain(base.cli_only.iter().map(String::as_str))
        .collect();

    fill(
        BASE,
        &[
            ("package", &layout.base_package()),
            ("line", &version.line),
            ("version", &version.version),
            ("release", &format!("{}.{}", version.release, system.tag)),
            ("system", &system.id),
            ("license", &version.license),
            ("source", &version.source),
            ("api", &version.api),
            ("prefix", &layout.prefix()),
            ("ini", &layout.ini()),
            ("ini_directory", &layout.ini_directory()),
            ("modules_directory", &layout.modules()),
            ("cflags", &compiler_options(system)),
            ("libraries", LIBRARIES),
            ("headers", HEADERS),
            ("libdir", &system.libdir),
            (
                "not_asked",
                &library::not_asked(&catalogue.libraries_of(&version.line)),
            ),
            (
                "library_modules",
                &join(
                    modules()
                        .filter(|(extension, _)| !extension.libraries.is_empty())
                        .map(|(_, module)| format!("{}.so", module.name)),
                    " ",
                ),
            ),
            ("configure", &options(catalogue, version, system)),
            ("requires", requires(&base.requires).trim_end()),
            ("devel_requires", &requires(&base.devel)),
            ("ini_changes", &ini_changes(&layout, &base.ini)),
            ("fpm_modules", &fpm.join(" ")),
            ("cli_modules", &cli.join(" ")),
            (
                "extension_modules",
                &join(modules().map(|(_, module)| module.shown()), " "),
            ),
            (
                "extension_packages",
                &join(
                    extensions.iter().map(|extension| {
                        extension_package(catalogue, &layout, &version.line, extension)
                    }),
                    "\n",
                ),
            ),
            (
                "extension_ini",
                &join(
                    modules().map(|(extension, module)| extension_ini(&layout, extension, module)),
                    "\n",
                ),
            ),
            (
                "extension_files",
                &join(
                    extensions
                        .iter()
                        .map(|extension| extension_files(&layout, extension)),
                    "\n",
                ),
            ),
        ],
    )
}

pub(crate) fn join(items: impl Iterator<Item = impl Into<String>>, between: &str) -> String {
    let items: Vec<String> = items.map(Into::into).collect();
    items.join(between)
}

/// The options of `configure`, one on each line.
fn options(catalogue: &Catalogue, version: &Version, system: &System) -> String {
    let paths = Layout::new(&version.line).options(&system.libdir);
    let extensions = with_php(catalogue, &version.line).flat_map(|extension| &extension.configure);
    let all = paths
        .iter()
        .chain(&catalogue.base.configure)
        .chain(&version.configure)
        .chain(extensions);
    join(all.map(|option| format!("    {option}")), " \\\n")
}

/// Each setting takes the place of the one PHP recommends, and has to be there
/// after: a setting PHP does not have in the file is a mistake in the recipe.
fn ini_changes(layout: &Layout, settings: &std::collections::BTreeMap<String, String>) -> String {
    let file = format!("%{{buildroot}}{}", layout.ini());
    settings
        .iter()
        .flat_map(|(setting, value)| {
            let pattern = setting.replace('.', "\\.");
            [
                format!("sed -i -E 's/^;?{pattern} *=.*/{setting} = {value}/' {file}"),
                format!("test \"$(grep -cx '{pattern} = {value}' {file})\" = 1"),
            ]
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Puts the values in the places of the words. A word without a value, or a
/// value without a word, is a mistake of ours and stops everything.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = template.to_owned();
    for (word, value) in values {
        let place = format!("@{word}@");
        assert!(text.contains(&place), "nothing uses {place}");
        text = text.replace(&place, value);
    }
    // A word is only small letters between two signs: "$@" is the shell's.
    let pieces: Vec<&str> = text.split('@').collect();
    let inside = pieces.get(1..pieces.len() - 1).unwrap_or_default();
    let left = inside.iter().find(|piece| {
        !piece.is_empty() && piece.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
    });
    assert!(left.is_none(), "nothing fills @{}@", left.unwrap_or(&""));
    text
}
