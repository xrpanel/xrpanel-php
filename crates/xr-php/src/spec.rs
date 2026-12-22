//! The file `rpmbuild` reads, written from the recipes. The commands are in
//! `spec/base.spec.in`; here are the words that change.

use crate::catalogue::Catalogue;
use crate::layout::Layout;
use crate::recipe::{System, Version};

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

/// The spec of a PHP line on a system: the base package and `devel`.
#[must_use]
pub fn spec(catalogue: &Catalogue, version: &Version, system: &System) -> String {
    let base = &catalogue.base;
    let layout = Layout::new(&version.line);
    let options: Vec<String> = layout
        .options(&system.libdir)
        .into_iter()
        .chain(base.configure.iter().cloned())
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
