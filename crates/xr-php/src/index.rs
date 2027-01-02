//! The index: one file that says which packages there are, and that is enough to
//! know if the ones somebody downloaded are the right ones.
//!
//! Who reads it trusts nothing else: not the address it came from, nor the names
//! of the files there. So what is refused here matters as much as what is read.
//! The format is in `docs/index-format.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

use crate::keys::Trusted;
use crate::packages::Kind;
use crate::recipe::Group;
use crate::source::sha256;

/// The number of the format. It changes when who reads the old one would
/// understand the new one wrongly; a field that is only new does not change it.
pub const FORMAT: u32 = 1;

/// What the index says it is, so a file signed for something else is not taken
/// for one.
pub const KIND: &str = "xrpanel-php-index";

/// The largest index anybody has to read.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// How far ahead of ours the clock of who made it may be.
const CLOCKS: Duration = Duration::hours(1);

/// Where packages are published.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel {
    /// What passed the tests, and nobody looked at yet.
    Testing,
    /// What a person approved.
    Stable,
}

impl Channel {
    /// For how long an index is good. After that it is refused, so that nobody
    /// can go on showing an old one and hide the fixes that came later.
    #[must_use]
    pub const fn validity(self) -> Duration {
        match self {
            Self::Testing => Duration::days(30),
            Self::Stable => Duration::days(90),
        }
    }

    /// The channel with this name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        [Self::Testing, Self::Stable]
            .into_iter()
            .find(|channel| channel.to_string() == name)
    }
}

impl fmt::Display for Channel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Testing => "testing",
            Self::Stable => "stable",
        })
    }
}

/// The index of a channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Index {
    /// Always [`KIND`].
    pub kind: String,
    /// Always [`FORMAT`].
    pub format: u32,
    /// The channel it is of.
    pub channel: Channel,
    /// One more than the index before it, in the same channel. Going back to
    /// older packages is a new index, with a higher number.
    pub number: u64,
    /// When it was made, `2027-01-01T12:00:00Z`.
    pub created: String,
    /// From when on it is refused.
    pub expires: String,
    /// The PHP lines.
    pub php: Vec<Line>,
    /// The packages, by system and by name.
    pub packages: Vec<Entry>,
}

/// A PHP line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// The line, `8.4`.
    pub line: String,
    /// The exact version, `8.4.29`.
    pub version: String,
    /// The last day of bug fixes, `2026-12-31`. Who reads it knows what day it
    /// is, so the index does not say if it is over.
    pub active_until: String,
    /// The last day of security fixes.
    pub security_until: String,
    /// The extensions that are PHP itself: always there, without a package.
    pub built_in: Vec<String>,
    /// The ones it does not have yet, because their authors have no stable
    /// version for it.
    pub waiting: Vec<String>,
}

/// A package, in one system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The name, `xr-php84-gd`.
    pub name: String,
    /// The version, `8.4.29`.
    pub version: String,
    /// The number of the package and the mark of the system, `1.el10`.
    pub release: String,
    /// The system, `almalinux-10`.
    pub system: String,
    /// The architecture, `x86_64`.
    pub arch: String,
    /// What it is.
    pub kind: Kind,
    /// The PHP line, `8.4`. A library is for all of them, and has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub php: Option<String>,
    /// The name of the extension, `gd`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extension: Option<String>,
    /// The group the extension is shown in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Group>,
    /// One line saying what it is.
    pub summary: String,
    /// Is it installed unless someone says otherwise?
    pub default: bool,
    /// Is it only for who is writing a site, and not for a server with sites?
    pub development: bool,
    /// The licenses, as an SPDX expression.
    pub license: String,
    /// The packages of this index it needs, in the same system.
    pub needs: Vec<String>,
    /// The directory the file is in, `testing-12`: the number of the index it was
    /// published with. What comes before it is a setting of who reads the index.
    pub place: String,
    /// The name of the file.
    pub file: String,
    /// The size of the file, in bytes.
    pub size: u64,
    /// The SHA-256 of the file.
    pub sha256: String,
}

impl Entry {
    /// The name the file has to have.
    #[must_use]
    pub fn file_name(&self) -> String {
        format!(
            "{}-{}-{}.{}.rpm",
            self.name, self.version, self.release, self.arch
        )
    }
}

/// Why an index, or a file, is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Nobody we believe signed it.
    Signature(String),
    /// It is not an index: it cannot be read, or does not say it is one.
    NotAnIndex(String),
    /// It is of a format made after this program.
    Format(u32),
    /// It is of the other channel.
    Channel {
        /// The one that was asked for.
        expected: Channel,
        /// The one it is of.
        found: Channel,
    },
    /// It is no longer good.
    Expired(String),
    /// It says it was made in the future, or is good for too long.
    Dates(String),
    /// It is older than one that was already accepted.
    Older {
        /// The number of the one that was accepted.
        last: u64,
        /// The number of this one.
        found: u64,
    },
    /// It has the number of one that was already accepted, and is another.
    SameNumber(u64),
    /// Something in it does not add up.
    Content(String),
    /// A file is not the one in the index.
    File(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnIndex(why) => write!(formatter, "it is not an index: {why}"),
            Self::Format(found) => write!(
                formatter,
                "its format is {found}, and this program only knows {FORMAT}"
            ),
            Self::Channel { expected, found } => {
                write!(formatter, "it is of {found}, and not of {expected}")
            }
            Self::Expired(when) => write!(formatter, "it expired on {when}"),
            Self::Older { last, found } => write!(
                formatter,
                "its number is {found}, and number {last} was already accepted"
            ),
            Self::SameNumber(number) => write!(
                formatter,
                "another index with the number {number} was already accepted"
            ),
            Self::Signature(why) | Self::Dates(why) | Self::Content(why) | Self::File(why) => {
                formatter.write_str(why)
            }
        }
    }
}

/// What somebody knows before reading an index.
#[derive(Debug, Clone, Copy)]
pub struct Reader<'a> {
    /// The channel that was asked for.
    pub channel: Channel,
    /// The keys that may sign the index of that channel, and of no other.
    pub trusted: &'a Trusted,
    /// The last index that was accepted, as it came, if there was one.
    pub last: Option<&'a [u8]>,
    /// What time it is.
    pub now: OffsetDateTime,
}

impl Index {
    /// The text that is signed and published.
    ///
    /// # Panics
    ///
    /// Never: everything in it can be written.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).expect("an index can be written");
        text.push('\n');
        text
    }

    /// Reads an index without asking if it still is good: to look at it, or at
    /// one that was accepted before.
    ///
    /// # Errors
    ///
    /// Why it cannot be one.
    pub fn parse(text: &[u8]) -> Result<Self, Refusal> {
        /// What is read before anything else: in another format, the rest may
        /// have changed.
        #[derive(Deserialize)]
        struct Head {
            kind: String,
            format: u32,
        }
        if text.len() > MAX_BYTES {
            return Err(Refusal::NotAnIndex("it is too large".to_owned()));
        }
        let not_one = |error: serde_json::Error| Refusal::NotAnIndex(error.to_string());
        let head: Head = serde_json::from_slice(text).map_err(not_one)?;
        if head.kind != KIND {
            return Err(Refusal::NotAnIndex(format!(
                "it says it is {:?}",
                head.kind
            )));
        }
        if head.format != FORMAT {
            return Err(Refusal::Format(head.format));
        }
        let index: Self = serde_json::from_slice(text).map_err(not_one)?;
        index.check_content().map_err(Refusal::Content)?;
        Ok(index)
    }

    /// Reads an index to use it. `signature` is the text of the file next to it.
    /// Nothing in the index is read before its signature is good.
    ///
    /// # Errors
    ///
    /// The first reason to refuse it.
    pub fn accept(text: &[u8], signature: &str, reader: Reader<'_>) -> Result<Self, Refusal> {
        reader
            .trusted
            .verify(text, signature)
            .map_err(Refusal::Signature)?;
        let index = Self::parse(text)?;
        if index.channel != reader.channel {
            return Err(Refusal::Channel {
                expected: reader.channel,
                found: index.channel,
            });
        }
        index.check_dates(reader.now)?;
        if let Some(last) = reader.last {
            index.check_number(text, last)?;
        }
        Ok(index)
    }

    /// Reads an index of the past, to know what was published: one of this channel
    /// that somebody we believe signed, whatever its dates and its number.
    ///
    /// # Errors
    ///
    /// The first reason to refuse it.
    pub fn of_the_past(
        text: &[u8],
        signature: &str,
        channel: Channel,
        trusted: &Trusted,
    ) -> Result<Self, Refusal> {
        trusted
            .verify(text, signature)
            .map_err(Refusal::Signature)?;
        let index = Self::parse(text)?;
        if index.channel == channel {
            Ok(index)
        } else {
            Err(Refusal::Channel {
                expected: channel,
                found: index.channel,
            })
        }
    }

    /// The entry of a file with this name.
    #[must_use]
    pub fn entry(&self, file: &str) -> Option<&Entry> {
        self.packages.iter().find(|entry| entry.file == file)
    }

    /// Is this file, whatever the place it came from, the one in the index?
    ///
    /// # Errors
    ///
    /// Why it is not.
    pub fn check_file(&self, path: &Path) -> Result<&Entry, Refusal> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let refuse = |why: String| Refusal::File(format!("{name}: {why}"));
        let entry = self
            .entry(&name)
            .ok_or_else(|| refuse("the index does not have it".to_owned()))?;
        let size = std::fs::metadata(path)
            .map_err(|error| refuse(error.to_string()))?
            .len();
        // First, because it costs nothing.
        if size != entry.size {
            return Err(refuse(format!(
                "it has {size} bytes, and the index says {}",
                entry.size
            )));
        }
        let found = sha256(path).map_err(|error| refuse(error.to_string()))?;
        if found != entry.sha256 {
            return Err(refuse(format!(
                "its SHA-256 is {found}, and the index says {}",
                entry.sha256
            )));
        }
        Ok(entry)
    }

    fn check_dates(&self, now: OffsetDateTime) -> Result<(), Refusal> {
        let created = moment(&self.created).map_err(Refusal::Dates)?;
        let expires = moment(&self.expires).map_err(Refusal::Dates)?;
        if created > now + CLOCKS {
            return Err(Refusal::Dates(format!(
                "it says it was made on {}, that has not come yet",
                self.created
            )));
        }
        if expires <= created || expires - created > self.channel.validity() {
            return Err(Refusal::Dates(format!(
                "it is good from {} to {}, and {} allows {} days",
                self.created,
                self.expires,
                self.channel,
                self.channel.validity().whole_days()
            )));
        }
        if expires <= now {
            return Err(Refusal::Expired(self.expires.clone()));
        }
        Ok(())
    }

    fn check_number(&self, text: &[u8], last: &[u8]) -> Result<(), Refusal> {
        let accepted = Self::parse(last)?;
        if accepted.channel != self.channel {
            // The numbers of two channels have nothing to do with each other.
            return Err(Refusal::Content(format!(
                "the last one that was accepted is of {}, and this is of {}",
                accepted.channel, self.channel
            )));
        }
        if self.number < accepted.number {
            return Err(Refusal::Older {
                last: accepted.number,
                found: self.number,
            });
        }
        if self.number == accepted.number && text != last {
            return Err(Refusal::SameNumber(self.number));
        }
        Ok(())
    }

    /// The names here become names of files and arguments of commands.
    fn check_content(&self) -> Result<(), String> {
        if self.number == 0 {
            return Err("the numbers start at 1".to_owned());
        }
        moment(&self.created)?;
        moment(&self.expires)?;
        let lines: BTreeSet<&str> = self.php.iter().map(|line| line.line.as_str()).collect();
        if lines.len() != self.php.len() {
            return Err("a PHP line is there twice".to_owned());
        }
        if self.packages.is_empty() {
            return Err("it has no packages".to_owned());
        }
        let mut names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let mut files: BTreeSet<&str> = BTreeSet::new();
        for entry in &self.packages {
            entry.check()?;
            let new = names.entry(&entry.system).or_default().insert(&entry.name);
            if !new || !files.insert(&entry.file) {
                return Err(format!("{} is there twice", entry.file));
            }
            if let Some(line) = entry.php.as_deref().filter(|line| !lines.contains(line)) {
                return Err(format!(
                    "{} is for PHP {line}, that is not there",
                    entry.file
                ));
            }
        }
        for entry in &self.packages {
            let here = &names[entry.system.as_str()];
            for need in &entry.needs {
                if !here.contains(need.as_str()) {
                    return Err(format!("{} needs {need}, that is not there", entry.file));
                }
            }
        }
        Ok(())
    }
}

impl Entry {
    fn check(&self) -> Result<(), String> {
        let plain = |text: &str, others: &[u8]| {
            text.starts_with(|c: char| c.is_ascii_alphanumeric())
                && text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || others.contains(&b))
        };
        let good = self.name.starts_with("xr-")
            && plain(&self.name, b"-_")
            && plain(&self.version, b".")
            && plain(&self.release, b".")
            && plain(&self.arch, b"_")
            && plain(&self.system, b"-")
            && plain(&self.place, b"-")
            && self.file == self.file_name();
        if !good {
            return Err(format!("{:?} is not the name of a package", self.file));
        }
        let digest = self.sha256.len() == 64
            && self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !digest || self.size == 0 {
            return Err(format!("{} has no size, or no SHA-256", self.file));
        }
        Ok(())
    }
}

/// Reads `2027-01-01T12:00:00Z`, and nothing that only looks like it.
fn moment(text: &str) -> Result<OffsetDateTime, String> {
    OffsetDateTime::parse(text, &Rfc3339)
        .ok()
        .filter(|moment| written(*moment) == text)
        .ok_or_else(|| format!("{text:?} is not a date such as 2027-01-01T12:00:00Z"))
}

/// The same, the other way around. Fractions of a second are left out.
///
/// # Panics
///
/// Never, in the years that have four digits.
#[must_use]
pub fn written(moment: OffsetDateTime) -> String {
    let moment = moment
        .to_offset(time::UtcOffset::UTC)
        .replace_nanosecond(0)
        .expect("zero is a nanosecond");
    moment.format(&Rfc3339).expect("the year has four digits")
}
