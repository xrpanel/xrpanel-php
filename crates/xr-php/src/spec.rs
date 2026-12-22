//! The file `rpmbuild` reads, written from the recipes. The commands are in
//! `spec/base.spec.in`; here are the words that change.

use crate::catalogue::Catalogue;
use crate::layout::Layout;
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

/// The extensions compiled together with PHP: the ones it brings, except those
/// that need a library of ours, which nothing builds yet.
pub fn extensions<'a>(
    catalogue: &'a Catalogue,
    version: &'a Version,
) -> impl Iterator<Item = &'a Extension> {
    catalogue
        .extensions_of(&version.line)
        .filter(|extension| extension.libraries.is_empty())
}

/// What is inside each extension package, for the tests of the packages: one
/// line each, with the name, the other extensions it needs, the modules as PHP
/// shows them, and the files.
#[must_use]
pub fn contents(catalogue: &Catalogue, version: &Version) -> String {
    let layout = Layout::new(&version.line);
    extensions(catalogue, version)
        .map(|extension| {
            let shown: Vec<&str> = extension.modules.iter().map(Module::shown).collect();
            let files: Vec<String> = extension
                .modules
                .iter()
                .flat_map(|module| files(&layout, module))
                .collect();
            format!(
                "{}|{}|{}|{}\n",
                extension.name,
                extension.needs.join(" "),
                shown.join(" "),
                files.join(" "),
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
fn extension_package(layout: &Layout, line: &str, extension: &Extension) -> String {
    let Extension { name, summary, .. } = extension;
    let needs: Vec<String> = std::iter::once(layout.base_package())
        .chain(
            extension
                .needs
                .iter()
                .map(|need| layout.extension_package(need)),
        )
        .map(|package| format!("Requires: {package} = %{{version}}-%{{release}}\n"))
        .collect();
    format!(
        "%package {name}\nSummary: {summary}, for PHP {line}\n{}\n\
         %description {name}\n{summary}, for PHP {line}.\n\
         Removing the package turns it off.\n",
        needs.concat()
    )
}

/// The commands that write the file that turns a module on.
fn extension_ini(layout: &Layout, extension: &Extension, module: &Module) -> String {
    format!(
        "printf '%%s\\n' '; From the package {}: removing it turns this off.' '{}' \\\n    \
         > %{{buildroot}}{}/{}",
        layout.extension_package(&extension.name),
        module.directive(),
        layout.ini_directory(),
        module.ini(),
    )
}

/// The files of the package of an extension.
fn extension_files(layout: &Layout, extension: &Extension) -> String {
    let files: Vec<String> = extension
        .modules
        .iter()
        .map(|module| {
            let [ini, library] = files(layout, module);
            format!("%config(noreplace) {ini}\n{library}\n")
        })
        .collect();
    format!("%files {}\n{}", extension.name, files.concat())
}

/// The spec of a PHP line on a system: the base package, `devel` and the
/// extensions.
#[must_use]
pub fn spec(catalogue: &Catalogue, version: &Version, system: &System) -> String {
    let base = &catalogue.base;
    let layout = Layout::new(&version.line);
    let extensions: Vec<&Extension> = extensions(catalogue, version).collect();
    let modules = || {
        extensions.iter().flat_map(|extension| {
            extension
                .modules
                .iter()
                .map(move |module| (*extension, module))
        })
    };
    let options: Vec<String> = layout
        .options(&system.libdir)
        .into_iter()
        .chain(base.configure.iter().cloned())
        .chain(
            extensions
                .iter()
                .flat_map(|extension| extension.configure.iter().cloned()),
        )
        .map(|option| format!("    {option}"))
        .collect();
    let requires: Vec<String> = base
        .devel
        .get(&system.family)
        .into_iter()
        .flatten()
        .map(|package| format!("Requires: {package}\n"))
        .collect();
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
            ("configure", &options.join(" \\\n")),
            ("devel_requires", &requires.concat()),
            ("ini_changes", &ini_changes(&layout, &base.ini)),
            ("fpm_modules", &fpm.join(" ")),
            ("cli_modules", &cli.join(" ")),
            (
                "extension_modules",
                &modules()
                    .map(|(_, module)| module.shown())
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            (
                "extension_packages",
                &extensions
                    .iter()
                    .map(|extension| extension_package(&layout, &version.line, extension))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            (
                "extension_ini",
                &modules()
                    .map(|(extension, module)| extension_ini(&layout, extension, module))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            (
                "extension_files",
                &extensions
                    .iter()
                    .map(|extension| extension_files(&layout, extension))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
        ],
    )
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
fn fill(template: &str, values: &[(&str, &str)]) -> String {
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
