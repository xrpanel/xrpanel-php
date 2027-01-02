//! Makes the index of a channel, from the recipes and from the files that were
//! made.
//!
//! What was published does not change: a package whose number is the same is the
//! file that is already there, even if it was compiled again since. So two
//! people with the same version have the same file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use time::OffsetDateTime;

use crate::catalogue::Catalogue;
use crate::index::{Channel, Entry, FORMAT, Index, KIND, Line, written};
use crate::packages::{Package, packages};
use crate::recipe::System;
use crate::source::sha256;

/// What an index is made from.
#[derive(Debug, Clone, Copy)]
pub struct Making<'a> {
    /// The recipes: they say which packages there are.
    pub catalogue: &'a Catalogue,
    /// The systems it is for. Every one of them, but in a rehearsal.
    pub systems: &'a [&'a System],
    /// The channel.
    pub channel: Channel,
    /// The directory with the packages that were made.
    pub files: &'a Path,
    /// The indexes of this channel that were published before, in any order.
    pub published: &'a [Index],
    /// What time it is.
    pub now: OffsetDateTime,
}

/// An index, and what has to be published with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    /// The index.
    pub index: Index,
    /// The files that were not published yet.
    pub new: Vec<PathBuf>,
}

/// Makes an index.
///
/// # Errors
///
/// Everything that is missing, or that should not be there.
pub fn make(making: Making<'_>) -> Result<Made, Vec<String>> {
    let mut problems = Vec::new();
    for other in making
        .published
        .iter()
        .filter(|index| index.channel != making.channel)
    {
        problems.push(format!(
            "the index number {} is of {}, and this one is of {}",
            other.number, other.channel, making.channel
        ));
    }
    let created = written(making.now);
    // Written like this, the order of the texts is the one of the dates.
    if let Some(later) = making
        .published
        .iter()
        .find(|index| index.created > created)
    {
        problems.push(format!(
            "the index number {} was made on {}, after this one",
            later.number, later.created
        ));
    }
    let published = match digests(making.published) {
        Ok(published) => published,
        Err(different) => {
            problems.extend(different);
            BTreeMap::new()
        }
    };
    let here = match found(making.files) {
        Ok(here) => here,
        Err(why) => {
            problems.push(why);
            BTreeMap::new()
        }
    };

    let last = making.published.iter().map(|index| index.number).max();
    let number = last.unwrap_or(0) + 1;
    let place = format!("{}-{number}", making.channel);

    let mut entries: BTreeMap<(String, String), Entry> = BTreeMap::new();
    let mut new = Vec::new();
    for system in making.systems {
        for version in making.catalogue.versions.values() {
            for package in packages(making.catalogue, version, system) {
                let key = (system.id.clone(), package.name.clone());
                // A library is there once, and not once for each PHP line.
                if entries.contains_key(&key) {
                    continue;
                }
                let mut entry = entry(package, system);
                if let Some(out) = published.get(entry.file.as_str()) {
                    out.place.clone_into(&mut entry.place);
                    entry.size = out.size;
                    out.sha256.clone_into(&mut entry.sha256);
                } else if let Some(path) = here.get(&entry.file) {
                    match measure(path) {
                        Ok(measured) => (entry.size, entry.sha256) = measured,
                        Err(why) => problems.push(why),
                    }
                    place.clone_into(&mut entry.place);
                    new.push(path.clone());
                } else {
                    problems.push(format!("{} was not made", entry.file));
                }
                entries.insert(key, entry);
            }
        }
    }
    let expected: BTreeSet<&str> = entries.values().map(|entry| entry.file.as_str()).collect();
    for file in here.keys().filter(|file| !expected.contains(file.as_str())) {
        problems.push(format!("{file} comes from no recipe"));
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    new.sort();
    let index = Index {
        kind: KIND.to_owned(),
        format: FORMAT,
        channel: making.channel,
        number,
        created,
        expires: written(making.now + making.channel.validity()),
        php: lines(making.catalogue),
        packages: entries.into_values().collect(),
    };
    Ok(Made { index, new })
}

fn lines(catalogue: &Catalogue) -> Vec<Line> {
    catalogue
        .versions
        .values()
        .map(|version| Line {
            line: version.line.clone(),
            version: version.version.clone(),
            active_until: version.active_until.clone(),
            security_until: version.security_until.clone(),
            built_in: version.built_in.clone(),
            waiting: version.waiting.clone(),
        })
        .collect()
}

fn entry(package: Package, system: &System) -> Entry {
    let (version, release) = package
        .version
        .split_once('-')
        .unwrap_or((package.version.as_str(), ""));
    let mut entry = Entry {
        version: version.to_owned(),
        release: release.to_owned(),
        system: system.id.clone(),
        arch: system.arch.clone(),
        name: package.name,
        kind: package.kind,
        php: package.php,
        extension: package.extension,
        group: package.group,
        summary: package.summary,
        default: package.default,
        development: package.development,
        license: package.license,
        needs: package.needs,
        place: String::new(),
        file: String::new(),
        size: 0,
        sha256: String::new(),
    };
    entry.file = entry.file_name();
    entry
}

/// What each file that was published is. The same name is always the same file.
fn digests(published: &[Index]) -> Result<BTreeMap<&str, &Entry>, Vec<String>> {
    let mut all: BTreeMap<&str, &Entry> = BTreeMap::new();
    let mut different = Vec::new();
    for entry in published.iter().flat_map(|index| &index.packages) {
        let known = *all.entry(&entry.file).or_insert(entry);
        let same =
            known.size == entry.size && known.sha256 == entry.sha256 && known.place == entry.place;
        if !same {
            different.push(format!("{} was published as two files", entry.file));
        }
    }
    if different.is_empty() {
        Ok(all)
    } else {
        Err(different)
    }
}

/// The packages in a directory, and in the ones inside it, by name.
fn found(directory: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut files = BTreeMap::new();
    let mut left = vec![directory.to_owned()];
    while let Some(directory) = left.pop() {
        let failed = |error: std::io::Error| format!("{}: {error}", directory.display());
        for item in fs::read_dir(&directory).map_err(failed)? {
            let path = item.map_err(failed)?.path();
            if path.is_dir() {
                left.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rpm") {
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                if let Some(other) = files.insert(name, path.clone()) {
                    return Err(format!(
                        "{} and {} have the same name",
                        other.display(),
                        path.display()
                    ));
                }
            }
        }
    }
    Ok(files)
}

fn measure(path: &Path) -> Result<(u64, String), String> {
    let failed = |error: std::io::Error| format!("{}: {error}", path.display());
    let size = fs::metadata(path).map_err(failed)?.len();
    Ok((size, sha256(path).map_err(failed)?))
}
