//! What is never built, whoever asks.
//!
//! The sites of a server run with functions such as `exec` blocked. These
//! extensions give a way around that, so no recipe may bring them in.

/// Modules that never exist in our packages, and why.
const MODULES: [(&str, &str); 7] = [
    (
        "ffi",
        "calls functions of the system directly, past the blocked functions",
    ),
    ("uopz", "changes the functions of PHP while it runs"),
    ("runkit7", "changes the functions of PHP while it runs"),
    ("componere", "changes classes and functions while they run"),
    ("dl_test", "is for testing PHP itself"),
    ("zend_test", "is for testing PHP itself"),
    (
        "pcntl",
        "starts and controls processes; it belongs to the command line only",
    ),
];

/// Options of `configure` that never appear, and why. The first ones bring the
/// modules above; the last ones are decided by the layout, not by a recipe.
const OPTIONS: [(&str, &str); 14] = [
    ("--with-ffi", "brings in ffi"),
    ("--enable-dl-test", "brings in dl_test"),
    ("--enable-zend-test", "brings in zend_test"),
    (
        "--with-ldap-sasl",
        "looks for libraries where an environment variable says",
    ),
    ("--enable-debug", "is for testing PHP itself"),
    ("--enable-zts", "changes the format of every extension"),
    ("--prefix", "is decided by the layout"),
    ("--sysconfdir", "is decided by the layout"),
    ("--datadir", "is decided by the layout"),
    ("--mandir", "is decided by the layout"),
    ("--localstatedir", "is decided by the layout"),
    ("--with-libdir", "is decided by the system"),
    ("--with-config-file-path", "is decided by the layout"),
    ("--with-config-file-scan-dir", "is decided by the layout"),
];

/// Parts of the extensions of others that never exist either, and why. A recipe
/// turns them off: their authors turn them on.
const PARTS: [(&str, &str, &str); 3] = [
    (
        "mongodb",
        "--with-mongodb-client-side-encryption",
        "loads a library, or starts a program, from wherever the site says",
    ),
    (
        "mongodb",
        "--with-mongodb-sasl",
        "loads libraries from the directory an environment variable says",
    ),
    (
        "memcached",
        "--enable-memcached-sasl",
        "loads libraries from the directory an environment variable says",
    ),
];

/// Why this module is forbidden, if it is.
#[must_use]
pub fn module(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    MODULES
        .iter()
        .find(|(module, _)| *module == name)
        .map(|(_, why)| *why)
}

/// Why this option is forbidden, if it is. The value does not matter:
/// `--with-ffi=shared` is `--with-ffi`. Only a part is there to be turned off.
#[must_use]
pub fn option(option: &str) -> Option<&'static str> {
    let (name, value) = option.split_once('=').unwrap_or((option, "yes"));
    let parts = PARTS
        .iter()
        .filter(|_| value != "no")
        .map(|&(_, option, why)| (option, why));
    OPTIONS
        .iter()
        .copied()
        .chain(parts)
        .find(|(option, _)| *option == name)
        .map(|(_, why)| why)
}

/// What the recipe of an extension has to say to turn those parts off.
pub fn turned_off(extension: &str) -> impl Iterator<Item = String> {
    PARTS
        .iter()
        .filter(move |(name, _, _)| *name == extension)
        .map(|(_, option, _)| format!("{option}=no"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dangerous_ones_are_refused_in_any_form() {
        for name in ["ffi", "FFI", "uopz", "pcntl"] {
            assert!(module(name).is_some(), "{name}");
        }
        for name in [
            "--with-ffi",
            "--with-ffi=shared",
            "--with-ldap-sasl",
            "--prefix=/usr",
        ] {
            assert!(option(name).is_some(), "{name}");
        }
    }

    #[test]
    fn the_ordinary_ones_pass() {
        assert_eq!(module("gd"), None);
        assert_eq!(option("--enable-gd=shared"), None);
        // The name has to be the whole one.
        assert_eq!(option("--with-ffiction"), None);
    }
}
