//! Every recipe, read from the disk.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

use crate::problem::Problem;
use crate::recipe::{Base, Extension, Library, System, Version};

/// Every recipe, by the name of its file.
#[derive(Debug, Clone)]
pub struct Catalogue {
    /// What every PHP version has.
    pub base: Base,
    /// The PHP lines.
    pub versions: BTreeMap<String, Version>,
    /// The extension packages.
    pub extensions: BTreeMap<String, Extension>,
    /// The libraries we build.
    pub libraries: BTreeMap<String, Library>,
    /// The systems.
    pub systems: BTreeMap<String, System>,
}

impl Catalogue {
    /// Reads the recipes of a directory.
    ///
    /// # Errors
    ///
    /// Every file that cannot be read, and not only the first one.
    pub fn read(directory: &Path) -> Result<Self, Vec<Problem>> {
        let mut problems = Vec::new();
        let base = read_file(directory, "base.toml", &mut problems);
        let versions = read_all(directory, "versions", &mut problems);
        let extensions = read_all(directory, "extensions", &mut problems);
        let libraries = read_all(directory, "libraries", &mut problems);
        let systems = read_all(directory, "systems", &mut problems);
        match base {
            Some(base) if problems.is_empty() => Ok(Self {
                base,
                versions,
                extensions,
                libraries,
                systems,
            }),
            _ => Err(problems),
        }
    }

    /// The extension packages of a PHP line, in the order of their names.
    pub fn extensions_of<'a>(&'a self, line: &'a str) -> impl Iterator<Item = &'a Extension> {
        self.extensions
            .values()
            .filter(move |extension| extension.php.iter().any(|php| php == line))
    }

    /// The other extensions one of them asks for in a PHP line: the ones it
    /// needs, and the ones it uses where the line has them.
    #[must_use]
    pub fn uses<'a>(&'a self, extension: &'a Extension, line: &str) -> Vec<&'a str> {
        let with = extension
            .outside
            .iter()
            .flat_map(|outside| outside.with.keys())
            .filter(|name| {
                self.extensions
                    .get(*name)
                    .is_some_and(|other| other.php.iter().any(|php| php == line))
            });
        extension
            .needs
            .iter()
            .chain(with)
            .map(String::as_str)
            .collect()
    }

    /// Is another extension compiled with the headers of this one?
    #[must_use]
    pub fn lends_headers(&self, name: &str) -> bool {
        self.extensions
            .values()
            .filter_map(|extension| extension.outside.as_ref())
            .any(|outside| outside.with.contains_key(name))
    }

    /// The libraries of these names and the ones they need, each one once and
    /// after the ones it needs: the order to compile them in.
    #[must_use]
    pub fn with_needs<'a>(&'a self, names: &[String]) -> Vec<&'a Library> {
        let mut seen = BTreeSet::new();
        let mut order = Vec::new();
        for name in names {
            self.visit(name, &mut seen, &mut order);
        }
        order
    }

    /// The libraries a PHP line uses, in the order to compile them in.
    #[must_use]
    pub fn libraries_of(&self, line: &str) -> Vec<&Library> {
        let names: Vec<String> = self
            .extensions_of(line)
            .flat_map(|extension| extension.libraries.iter().cloned())
            .collect();
        self.with_needs(&names)
    }

    /// All the libraries, in the order to compile them in.
    #[must_use]
    pub fn all_libraries(&self) -> Vec<&Library> {
        let names: Vec<String> = self.libraries.keys().cloned().collect();
        self.with_needs(&names)
    }

    fn visit<'a>(&'a self, name: &str, seen: &mut BTreeSet<&'a str>, order: &mut Vec<&'a Library>) {
        // The rules refuse a library that does not exist or needs itself.
        if let Some((name, library)) = self.libraries.get_key_value(name)
            && seen.insert(name)
        {
            for need in &library.needs {
                self.visit(need, seen, order);
            }
            order.push(library);
        }
    }
}

fn read_all<T: DeserializeOwned>(
    directory: &Path,
    kind: &str,
    problems: &mut Vec<Problem>,
) -> BTreeMap<String, T> {
    let entries = match fs::read_dir(directory.join(kind)) {
        Ok(entries) => entries,
        Err(error) => {
            problems.push(Problem::new(kind, format!("cannot be read: {error}")));
            return BTreeMap::new();
        }
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        // Hidden files are of the editor or of the system, not recipes.
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();

    let mut recipes = BTreeMap::new();
    for name in names {
        let file = format!("{kind}/{name}");
        let Some(stem) = name.strip_suffix(".toml") else {
            problems.push(Problem::new(file, "is not a .toml file"));
            continue;
        };
        if let Some(recipe) = read_file(directory, &file, problems) {
            recipes.insert(stem.to_owned(), recipe);
        }
    }
    if recipes.is_empty() && problems.is_empty() {
        problems.push(Problem::new(kind, "has no recipe"));
    }
    recipes
}

fn read_file<T: DeserializeOwned>(
    directory: &Path,
    file: &str,
    problems: &mut Vec<Problem>,
) -> Option<T> {
    let text = match fs::read_to_string(directory.join(file)) {
        Ok(text) => text,
        Err(error) => {
            problems.push(Problem::new(file, format!("cannot be read: {error}")));
            return None;
        }
    };
    match toml::from_str(&text) {
        Ok(recipe) => Some(recipe),
        Err(error) => {
            problems.push(Problem::new(file, error.to_string().trim_end().to_owned()));
            None
        }
    }
}
