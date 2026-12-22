//! Who signed a file, read from what `gpg --status-fd` says.
//!
//! The keys come from the same place as the file, so having them proves
//! nothing. What proves is the fingerprint: it is written in the recipe, and
//! nobody can make another key with the same one.

/// The words of `gpg` that mean the signature is not good. One of them is
/// enough to refuse, even next to a good signature.
const REFUSALS: [(&str, &str); 7] = [
    ("BADSIG", "the signature is not of this file"),
    ("ERRSIG", "the signature could not be checked"),
    ("NO_PUBKEY", "the key that signed it is not in the keyring"),
    ("EXPSIG", "the signature has expired"),
    ("EXPKEYSIG", "the key that signed it has expired"),
    ("REVKEYSIG", "the key that signed it was revoked"),
    ("NODATA", "there is no signature"),
];

/// The fingerprint of the key that signed, when it is one of these.
///
/// # Errors
///
/// Why the signature is refused.
pub fn signer(status: &str, allowed: &[String]) -> Result<String, String> {
    let lines: Vec<Vec<&str>> = status
        .lines()
        .filter_map(|line| line.strip_prefix("[GNUPG:] "))
        .map(|line| line.split_whitespace().collect())
        .collect();
    for (word, why) in REFUSALS {
        if lines.iter().any(|line| line.first() == Some(&word)) {
            return Err(why.to_owned());
        }
    }
    // VALIDSIG ends with the fingerprint of the main key: the signature may
    // have been made with a key under it.
    let signers: Vec<&str> = lines
        .iter()
        .filter(|line| line.first() == Some(&"VALIDSIG") && line.len() >= 11)
        .filter_map(|line| line.last().copied())
        .collect();
    let good = lines
        .iter()
        .filter(|line| line.first() == Some(&"GOODSIG"))
        .count();
    if signers.is_empty() || good != signers.len() {
        return Err("there is no good signature".to_owned());
    }
    match signers
        .iter()
        .find(|signer| !allowed.iter().any(|allowed| allowed == *signer))
    {
        Some(stranger) => Err(format!(
            "it was signed by {stranger}, who is not in the recipe"
        )),
        None => Ok(signers[0].to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALVIN: &str = "9D7F99A0CB8F05C8A6958D6256A97AF7600A39A6";
    const OTHER: &str = "0000000000000000000000000000000000000000";

    /// What gpg said about the source of PHP 8.4.29.
    fn good(main: &str) -> String {
        format!(
            "[GNUPG:] NEWSIG\n\
             [GNUPG:] KEY_CONSIDERED {main} 0\n\
             [GNUPG:] SIG_ID abc 2026-12-15 1797351908\n\
             [GNUPG:] GOODSIG 56A97AF7600A39A6 Calvin Buckley (PHP) <calvinb@php.net>\n\
             [GNUPG:] VALIDSIG {CALVIN} 2026-12-15 1797351908 0 4 0 22 10 00 {main}\n\
             [GNUPG:] TRUST_UNDEFINED 0 pgp\n"
        )
    }

    fn allowed() -> Vec<String> {
        vec![CALVIN.to_owned()]
    }

    #[test]
    fn a_release_manager_is_accepted() {
        assert_eq!(signer(&good(CALVIN), &allowed()), Ok(CALVIN.to_owned()));
    }

    #[test]
    fn a_good_signature_of_someone_else_is_refused() {
        assert_eq!(
            signer(&good(OTHER), &allowed()),
            Err(format!(
                "it was signed by {OTHER}, who is not in the recipe"
            ))
        );
        // The name is worth nothing: anyone makes a key with any name.
        assert!(signer(&good(CALVIN), &[]).is_err());
    }

    #[test]
    fn a_refusal_wins_over_a_good_signature() {
        for (word, why) in REFUSALS {
            let status = format!("{}[GNUPG:] {word} 56A97AF7600A39A6\n", good(CALVIN));
            assert_eq!(signer(&status, &allowed()), Err(why.to_owned()), "{word}");
        }
    }

    #[test]
    fn nothing_and_half_are_refused() {
        for status in [
            "",
            "gpg: Good signature from \"Calvin Buckley\"\n",
            "[GNUPG:] GOODSIG 56A97AF7600A39A6 Calvin Buckley\n",
            "[GNUPG:] VALIDSIG 9D7F99A0CB8F05C8A6958D6256A97AF7600A39A6\n",
        ] {
            assert!(signer(status, &allowed()).is_err(), "{status:?}");
        }
        let two = format!("{}{}", good(CALVIN), good(OTHER));
        assert!(
            signer(&two, &allowed()).is_err(),
            "every signer has to be known"
        );
    }
}
