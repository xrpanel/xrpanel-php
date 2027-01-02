//! The commands about the index and its keys.

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use time::OffsetDateTime;
use xr_php::Catalogue;
use xr_php::index::{self, Channel, Index, Reader};
use xr_php::index_build::{self, Making};
use xr_php::keys::{self, SigningKey, Trusted};
use xr_php::recipe::System;

use crate::{Command, find_system};

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The commands that have nothing to do with the recipes.
pub fn without_recipes(command: &Command) -> Option<Result<String, String>> {
    match command {
        Command::NewKey {
            name,
            private,
            public,
        } => Some(new_key(name, private, public)),
        Command::SignIndex { index, trust } => Some(sign_index(index, trust)),
        Command::CheckIndex {
            index,
            trust,
            channel,
            last,
            file,
            past,
        } => Some(check_index(
            index,
            trust,
            *channel,
            last.as_deref(),
            file,
            *past,
        )),
        Command::IndexFiles { index, system } => {
            Some(parsed(index).map(|index| places(&index, system.as_deref())))
        }
        Command::ShowIndex { index } => Some(parsed(index).map(|index| show(&index))),
        _ => None,
    }
}

/// An index, to look at it.
fn parsed(path: &Path) -> Result<Index, String> {
    Index::parse(&read(path)?).map_err(|why| format!("{}: {why}", path.display()))
}

/// Where each file is, in one system or in all of them.
fn places(index: &Index, system: Option<&str>) -> String {
    let mut text = String::new();
    for entry in &index.packages {
        if system.is_none_or(|system| system == entry.system) {
            // Writing to a String never fails.
            let _ = writeln!(text, "{}/{}", entry.place, entry.file);
        }
    }
    text
}

fn read_text(path: &Path) -> Result<String, String> {
    String::from_utf8(read(path)?).map_err(|_| format!("{}: it is not text", path.display()))
}

fn trusted(path: &Path) -> Result<Trusted, String> {
    Trusted::read(&read_text(path)?).map_err(|why| format!("{}: {why}", path.display()))
}

/// Writes a file that is not there yet.
fn write_new(path: &Path, text: &str, mode: u32) -> Result<(), String> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn new_key(name: &str, private: &Path, public: &Path) -> Result<String, String> {
    let (key, text) = SigningKey::new(name)?;
    write_new(private, &text, 0o600)?;
    write_new(public, &key.public(), 0o644)?;
    Ok(key.public())
}

/// The signature of `index.json` is in `index.json.sig`.
fn signature_of(index: &Path) -> PathBuf {
    let mut name = index.as_os_str().to_owned();
    name.push(".sig");
    PathBuf::from(name)
}

fn sign_index(path: &Path, trust: &Path) -> Result<String, String> {
    let text = std::env::var("XR_INDEX_KEY").map_err(|_| "XR_INDEX_KEY has no key".to_owned())?;
    let key = SigningKey::read(&text)?;
    let text = read(path)?;
    let index = Index::parse(&text).map_err(|why| format!("{}: {why}", path.display()))?;
    if !key.name().starts_with(&keys::prefix(index.channel)) {
        return Err(format!(
            "the key {} is not of {}: nothing was signed",
            key.name(),
            index.channel
        ));
    }
    let signature = key.sign(&text);
    // With a key nobody knows, everybody would refuse it.
    trusted(trust)?.verify(&text, &signature)?;
    let into = signature_of(path);
    fs::write(&into, signature).map_err(|error| format!("{}: {error}", into.display()))?;
    Ok(format!("{}: signed by {}\n", path.display(), key.name()))
}

fn check_index(
    path: &Path,
    trust: &Path,
    channel: Channel,
    last: Option<&Path>,
    files: &[PathBuf],
    past: bool,
) -> Result<String, String> {
    let text = read(path)?;
    let signature = read_text(&signature_of(path))?;
    let last = last.map(read).transpose()?;
    let trusted = trusted(trust)?;
    let reader = Reader {
        channel,
        trusted: &trusted,
        last: last.as_deref(),
        now: OffsetDateTime::now_utc(),
    };
    let refused = |why: index::Refusal| format!("{}: refused: {why}", path.display());
    let index = if past {
        Index::of_the_past(&text, &signature, channel, &trusted)
    } else {
        Index::accept(&text, &signature, reader)
    }
    .map_err(refused)?;
    for file in files {
        index.check_file(file).map_err(refused)?;
    }
    Ok(format!(
        "index: ok ({channel}, number {}, {} packages, good until {}, {} files checked)\n",
        index.number,
        index.packages.len(),
        index.expires,
        files.len()
    ))
}

/// Writes the index of a channel, and lists the files to publish with it.
pub fn make(
    catalogue: &Catalogue,
    channel: Channel,
    files: &Path,
    published: &[PathBuf],
    systems: &[String],
    into: &Path,
) -> Result<String, String> {
    let systems: Vec<&System> = if systems.is_empty() {
        catalogue.systems.values().collect()
    } else {
        systems
            .iter()
            .map(|id| find_system(catalogue, id))
            .collect::<Result<_, _>>()?
    };
    let published: Vec<Index> = published
        .iter()
        .map(|path| Index::parse(&read(path)?).map_err(|why| format!("{}: {why}", path.display())))
        .collect::<Result<_, String>>()?;
    let made = index_build::make(Making {
        catalogue,
        systems: &systems,
        channel,
        files,
        published: &published,
        now: OffsetDateTime::now_utc(),
    })
    .map_err(|problems| format!("no index was made:\n  {}", problems.join("\n  ")))?;
    fs::write(into, made.index.text()).map_err(|error| format!("{}: {error}", into.display()))?;
    let lines: Vec<String> = made
        .new
        .iter()
        .map(|path| format!("{}\n", path.display()))
        .collect();
    Ok(lines.concat())
}

/// What the tests of the packages compare with the packages themselves.
fn show(index: &Index) -> String {
    let mut text = String::new();
    for entry in &index.packages {
        // Writing to a String never fails.
        let _ = writeln!(
            text,
            "{}|{}|{}|{}|{}|{}|{}|{}",
            entry.file,
            entry.name,
            entry.version,
            entry.release,
            entry.arch,
            entry.size,
            entry.license,
            entry.needs.join(" ")
        );
    }
    text
}
