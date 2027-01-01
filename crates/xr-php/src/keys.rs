//! The signature of the index: ed25519, over the bytes of the file.
//!
//! The files have the same form as the ones of the releases of the panel, so who
//! reads one reads the other. The keys are not the same, and never will be: the
//! ones of here are within reach of the CI.

use std::fmt;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ring::rand::SystemRandom;
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair as _, UnparsedPublicKey};

use crate::index::Channel;

/// How many keys of a channel are good at the same time: the one in use, and the
/// next one, while everybody gets to know it.
pub const MAX_TRUSTED: usize = 2;

/// A private key. It is never shown, not even by mistake.
pub struct SigningKey {
    name: String,
    pair: Ed25519KeyPair,
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SigningKey")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// The name of the keys of a channel starts like this, so that one is not taken
/// for the other.
#[must_use]
pub fn prefix(channel: Channel) -> String {
    format!("php-{channel}-")
}

fn is_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}

impl SigningKey {
    /// Makes a key, and the text of its file. The text is the key: whoever has it
    /// can sign.
    ///
    /// # Errors
    ///
    /// The name is not good, or the system has no random numbers to give.
    pub fn new(name: &str) -> Result<(Self, String), String> {
        let document = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .map_err(|_| "the system gave no random numbers".to_owned())?;
        let key = Self::open(name, document.as_ref())?;
        let text = format!(
            "# A private key of the PHP packages of xrpanel. Never in a repository.\n\
             key_id={name}\npkcs8={}\n",
            STANDARD.encode(document.as_ref())
        );
        Ok((key, text))
    }

    /// Reads the text of the file of a key.
    ///
    /// # Errors
    ///
    /// What is wrong with it, without repeating any of it.
    pub fn read(text: &str) -> Result<Self, String> {
        let field = |name: &str| {
            text.lines()
                .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix('='))
                .ok_or_else(|| format!("the private key has no {name}="))
        };
        let document = STANDARD
            .decode(field("pkcs8")?)
            .map_err(|_| "the private key is not in base64".to_owned())?;
        Self::open(field("key_id")?, &document)
    }

    fn open(name: &str, document: &[u8]) -> Result<Self, String> {
        if !is_name(name) {
            return Err(format!("{name:?} is not the name of a key"));
        }
        let pair = Ed25519KeyPair::from_pkcs8(document)
            .map_err(|_| "the private key is not one of ed25519".to_owned())?;
        Ok(Self {
            name: name.to_owned(),
            pair,
        })
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The public part, as [`Trusted::read`] reads it.
    #[must_use]
    pub fn public(&self) -> String {
        format!(
            "{} {}\n",
            self.name,
            STANDARD.encode(self.pair.public_key())
        )
    }

    /// The text of the file of a signature.
    #[must_use]
    pub fn sign(&self, bytes: &[u8]) -> String {
        format!("{} {}\n", self.name, STANDARD.encode(self.pair.sign(bytes)))
    }
}

/// The public keys somebody believes, for one channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trusted {
    keys: Vec<(String, [u8; 32])>,
}

impl Trusted {
    /// Reads public keys, one on each line: the name and the key.
    ///
    /// # Errors
    ///
    /// The line that is not a key, and a list that is empty, too long or with the
    /// same key twice.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut keys: Vec<(String, [u8; 32])> = Vec::new();
        let lines = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'));
        for line in lines {
            let (name, bytes) =
                line_of::<32>(line).ok_or_else(|| format!("{line:?} is not a public key"))?;
            if keys
                .iter()
                .any(|(other, key)| other == name || *key == bytes)
            {
                return Err(format!("the key {name} is there twice"));
            }
            keys.push((name.to_owned(), bytes));
        }
        if keys.is_empty() || keys.len() > MAX_TRUSTED {
            return Err(format!(
                "there are {} keys, and not 1 or {MAX_TRUSTED}",
                keys.len()
            ));
        }
        Ok(Self { keys })
    }

    /// The names of the keys.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(|(name, _)| name.as_str())
    }

    /// Do two lists have a key in common, whatever its name?
    #[must_use]
    pub fn shares_a_key_with(&self, other: &Self) -> bool {
        self.keys
            .iter()
            .any(|(_, key)| other.keys.iter().any(|(_, known)| known == key))
    }

    /// Did one of these keys sign these bytes? The name of the one that did.
    ///
    /// # Errors
    ///
    /// Why the signature is refused.
    pub fn verify(&self, bytes: &[u8], signature: &str) -> Result<&str, String> {
        let (name, signature) = line_of::<64>(signature.trim_end_matches('\n'))
            .ok_or_else(|| "the signature is not a name and a signature".to_owned())?;
        let (name, key) = self
            .keys
            .iter()
            .find(|(known, _)| known == name)
            .ok_or_else(|| format!("nobody here believes the key {name}"))?;
        UnparsedPublicKey::new(&ED25519, key)
            .verify(bytes, &signature)
            .map_err(|_| format!("the signature of {name} is not of this file"))?;
        Ok(name)
    }
}

/// A name and some bytes in base64, and nothing else.
fn line_of<const SIZE: usize>(line: &str) -> Option<(&str, [u8; SIZE])> {
    let (name, text) = line.split_once(' ')?;
    let bytes = STANDARD.decode(text).ok()?;
    is_name(name).then_some((name, bytes.try_into().ok()?))
}
