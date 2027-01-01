//! The source code of what we compile, checked before it is used.
//!
//! A file only gets its final name after it passed everything: whoever finds
//! `php-8.4.29.tar.xz` in the directory knows it is good. What is refused is
//! removed.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest as _, Sha256};

use crate::catalogue::Catalogue;
use crate::recipe::Version;
use crate::signature;

/// The keys of the release managers, all together, at php.net.
const KEYRING: &str = "https://www.php.net/distributions/php-keyring.gpg";

/// Where the files come from.
#[derive(Debug, Clone)]
pub enum Origin {
    /// Their own addresses.
    Network,
    /// A directory that already has them, for a build without network.
    Directory(PathBuf),
}

/// A file that was checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// Where it is.
    pub path: PathBuf,
    /// Its SHA-256.
    pub sha256: String,
    /// The fingerprint of who signed it, for the source of PHP.
    pub signed_by: Option<String>,
}

/// Puts in `into` the source of all our libraries, checked. They are not of one
/// PHP line: they are compiled once, for all.
///
/// # Errors
///
/// The first file that could not be had or was refused, and why.
pub fn libraries(
    catalogue: &Catalogue,
    origin: &Origin,
    into: &Path,
) -> Result<Vec<Checked>, String> {
    make(into)?;
    let mut checked = Vec::new();
    for library in catalogue.all_libraries() {
        checked.push(by_digest(&library.source, &library.sha256, origin, into)?);
    }
    Ok(checked)
}

/// Puts in `into` the source of the extensions of a PHP line that do not come
/// with PHP, checked.
///
/// # Errors
///
/// The first file that could not be had or was refused, and why.
pub fn extensions(
    catalogue: &Catalogue,
    line: &str,
    origin: &Origin,
    into: &Path,
) -> Result<Vec<Checked>, String> {
    make(into)?;
    let mut checked = Vec::new();
    let outside = catalogue
        .extensions_of(line)
        .filter_map(|extension| extension.outside.as_ref());
    for outside in outside {
        checked.push(by_digest(&outside.source, &outside.sha256, origin, into)?);
    }
    Ok(checked)
}

/// A file nobody signed for us: the digest in the recipe is what says it is the
/// one that was looked at.
fn by_digest(address: &str, sha256: &str, origin: &Origin, into: &Path) -> Result<Checked, String> {
    let part = fetch(address, origin, into)?;
    check_sha256(&part, sha256)?;
    Ok(Checked {
        path: keep(&part)?,
        sha256: sha256.to_owned(),
        signed_by: None,
    })
}

fn make(directory: &Path) -> Result<(), String> {
    fs::create_dir_all(directory).map_err(|error| format!("{}: {error}", directory.display()))
}

/// Puts in `into` the source of a PHP line, checked.
///
/// # Errors
///
/// The source could not be had or was refused, and why.
pub fn php(version: &Version, origin: &Origin, into: &Path) -> Result<Checked, String> {
    make(into)?;
    let part = fetch(&version.source, origin, into)?;
    check_sha256(&part, &version.sha256)?;
    let signature = fetch(&format!("{}.asc", version.source), origin, into)?;
    let keyring = fetch(KEYRING, origin, into)?;
    let status = gpg_status(&part, &signature, &keyring, into)?;
    let signer = signature::signer(&status, &version.signed_by).map_err(|why| {
        remove(&part);
        format!("{}: refused: {why}", version.source)
    })?;
    // Kept for a build without network, which checks everything again.
    keep(&signature)?;
    keep(&keyring)?;
    Ok(Checked {
        path: keep(&part)?,
        sha256: version.sha256.clone(),
        signed_by: Some(signer),
    })
}

/// Brings one file, under a name that says it was not checked yet.
fn fetch(address: &str, origin: &Origin, into: &Path) -> Result<PathBuf, String> {
    let name = address.rsplit('/').next().unwrap_or(address);
    let part = into.join(format!("{name}.part"));
    match origin {
        Origin::Directory(directory) => {
            fs::copy(directory.join(name), &part)
                .map_err(|error| format!("{}: {error}", directory.join(name).display()))?;
        }
        Origin::Network => {
            let done = Command::new("curl")
                .args(["--fail", "--silent", "--show-error", "--location"])
                .args(["--proto", "=https", "--proto-redir", "=https"])
                // A server that answers with an error for a while is asked again.
                .args(["--retry", "5", "--retry-all-errors"])
                .args(["--connect-timeout", "30", "--output"])
                .arg(&part)
                .arg(address)
                .stdin(Stdio::null())
                .status()
                .map_err(|error| format!("curl: {error}"))?;
            if !done.success() {
                remove(&part);
                return Err(format!("{address}: could not be downloaded"));
            }
        }
    }
    Ok(part)
}

fn check_sha256(part: &Path, expected: &str) -> Result<(), String> {
    let found = sha256(part).map_err(|error| format!("{}: {error}", part.display()))?;
    if found == expected {
        return Ok(());
    }
    remove(part);
    let name = part.with_extension("");
    Err(format!(
        "{}: refused: its SHA-256 is {found}, and the recipe says {expected}",
        name.file_name().unwrap_or_default().to_string_lossy()
    ))
}

/// The SHA-256 of a file, in small letters.
///
/// # Errors
///
/// The file could not be read.
pub fn sha256(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
    }
    let mut text = String::with_capacity(64);
    for byte in digest.finalize() {
        // Writing to a String never fails.
        let _ = write!(text, "{byte:02x}");
    }
    Ok(text)
}

/// What gpg says about the signature, in a key directory made for this and
/// removed after: the keys of whoever runs it have no say.
fn gpg_status(
    file: &Path,
    signature: &Path,
    keyring: &Path,
    into: &Path,
) -> Result<String, String> {
    let home = into.join(".gnupg");
    let fail = |error: io::Error| format!("{}: {error}", home.display());
    if home.exists() {
        fs::remove_dir_all(&home).map_err(fail)?;
    }
    fs::create_dir(&home).map_err(fail)?;
    fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).map_err(fail)?;
    let run = |arguments: &[&Path]| {
        Command::new("gpg")
            .env("LC_ALL", "C")
            .arg("--homedir")
            .arg(&home)
            .args(["--batch", "--no-tty", "--quiet", "--status-fd", "1"])
            .args(arguments)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|error| format!("gpg: {error}"))
    };
    let status = run(&[Path::new("--import"), keyring])
        .and_then(|_| run(&[Path::new("--verify"), signature, file]));
    // A failure to clean up must not hide the answer.
    let _ = fs::remove_dir_all(&home);
    // The words decide, not the exit code: a keyring with one key gpg does not
    // understand ends the import with an error, and the others are good.
    status.map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Gives the file its final name.
fn keep(part: &Path) -> Result<PathBuf, String> {
    let path = part.with_extension("");
    fs::rename(part, &path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

/// Removes what was refused. It has the name of something unchecked, so if it
/// stays behind nobody takes it for good.
fn remove(part: &Path) {
    let _ = fs::remove_file(part);
}
