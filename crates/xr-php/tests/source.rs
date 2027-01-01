//! The source is only used when it is the right file, signed by the right
//! person. Every test plays php.net with a directory, a small file in place of
//! PHP and keys made on the spot.
//!
//! They need `gpg`. Where it is not installed they say so and pass; in the CI,
//! where it always is, its absence is an error.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use xr_php::Catalogue;
use xr_php::source::{self, Checked, Origin, sha256};

const PHP: &str = "php-8.4.29.tar.xz";
const AOM: &str = "libaom-3.15.3.tar.gz";
const AVIF: &str = "libavif-1.4.2.tar.gz";
const SODIUM: &str = "libsodium-1.0.22.tar.gz";

/// php.net, in a directory.
struct Site {
    root: PathBuf,
    catalogue: Catalogue,
}

impl Site {
    /// Everything good: PHP signed by the release manager of the recipe.
    /// `None` when there is no gpg.
    fn new(name: &str) -> Option<Self> {
        let has_gpg = Command::new("gpg")
            .arg("--version")
            .stdout(Stdio::null())
            .status()
            .is_ok();
        if !has_gpg {
            assert!(std::env::var_os("CI").is_none(), "the CI has to have gpg");
            eprintln!("skipped: gpg is not installed");
            return None;
        }
        // Short on purpose: gpg refuses key directories with long names.
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        if root.exists() {
            fs::remove_dir_all(&root).expect("the old one goes away");
        }
        fs::create_dir_all(root.join("site")).expect("the site is made");
        let recipes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
        let mut site = Self {
            root,
            catalogue: Catalogue::read(&recipes).expect("the recipes are read"),
        };

        let manager = site.key("manager");
        fs::write(site.file(PHP), "the source of PHP").expect("PHP is written");
        site.sign("manager", PHP);
        site.publish_keys("manager");

        let digest = sha256(&site.file(PHP)).expect("PHP is read");
        let version = site
            .catalogue
            .versions
            .get_mut("8.4")
            .expect("8.4 is there");
        version.sha256 = digest;
        version.signed_by = vec![manager];
        let directory = site.root.join("site");
        for (name, library) in &mut site.catalogue.libraries {
            let file = library.source.rsplit('/').next().expect("it has a name");
            let path = directory.join(file);
            fs::write(&path, format!("the source of {name}")).expect("it is written");
            library.sha256 = sha256(&path).expect("it is read");
        }
        for extension in site.catalogue.extensions.values_mut() {
            if let Some(outside) = &mut extension.outside {
                let path = site
                    .root
                    .join("site")
                    .join(outside.source.rsplit('/').next().expect("it has a name"));
                fs::write(&path, &extension.name).expect("it is written");
                outside.sha256 = sha256(&path).expect("it is read");
            }
        }
        Some(site)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.root.join("site").join(name)
    }

    fn gpg(&self, who: &str, arguments: &[&str]) -> String {
        let home = self.root.join(who);
        let output = Command::new("gpg")
            .arg("--homedir")
            .arg(&home)
            .args(["--batch", "--yes", "--quiet", "--pinentry-mode", "loopback"])
            .args(["--passphrase", ""])
            .args(arguments)
            .current_dir(self.root.join("site"))
            .stdin(Stdio::null())
            .output()
            .expect("gpg runs");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("gpg answers in text")
    }

    /// Makes a key, always with the same name: a name proves nothing.
    fn key(&self, who: &str) -> String {
        use std::os::unix::fs::PermissionsExt as _;
        let home = self.root.join(who);
        fs::create_dir(&home).expect("the key directory is made");
        fs::set_permissions(&home, fs::Permissions::from_mode(0o700)).expect("it is private");
        self.gpg(
            who,
            &[
                "--quick-generate-key",
                "PHP <php@example.org>",
                "ed25519",
                "sign",
                "never",
            ],
        );
        let listing = self.gpg(who, &["--with-colons", "--list-keys"]);
        listing
            .lines()
            .find_map(|line| line.strip_prefix("fpr:"))
            .map(|rest| rest.trim_matches(':').to_owned())
            .expect("the key has a fingerprint")
    }

    fn sign(&self, who: &str, name: &str) {
        self.gpg(
            who,
            &[
                "--armor",
                "--output",
                &format!("{name}.asc"),
                "--detach-sign",
                name,
            ],
        );
    }

    fn publish_keys(&self, who: &str) {
        self.gpg(who, &["--output", "php-keyring.gpg", "--export"]);
    }

    fn target(&self) -> PathBuf {
        self.root.join("into")
    }

    fn obtain(&self) -> Result<Vec<Checked>, String> {
        let origin = Origin::Directory(self.root.join("site"));
        self.obtain_from(&origin, &self.target())
    }

    /// PHP, its extensions, and then the libraries.
    fn obtain_from(&self, origin: &Origin, into: &Path) -> Result<Vec<Checked>, String> {
        let mut checked = vec![source::php(&self.catalogue.versions["8.4"], origin, into)?];
        checked.extend(source::extensions(&self.catalogue, "8.4", origin, into)?);
        checked.extend(source::libraries(&self.catalogue, origin, into)?);
        Ok(checked)
    }

    /// The answer is a refusal with these words, and PHP is not left behind
    /// under a name someone could take for good.
    fn refuses(&self, words: &str) {
        let answer = self.obtain().expect_err("it has to be refused");
        assert!(answer.contains(words), "{answer:?} does not say {words:?}");
        assert!(!self.target().join(PHP).exists(), "PHP was left behind");
        assert!(
            !self.target().join(".gnupg").exists(),
            "the keys were left behind"
        );
    }
}

#[test]
fn the_right_file_signed_by_the_right_person() {
    let Some(site) = Site::new("s-good") else {
        return;
    };
    let checked = site.obtain().expect("everything is good");
    let names: Vec<_> = checked
        .iter()
        .map(|file| {
            file.path
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    // The extensions, and then the libraries, by name.
    let extensions = [
        "apcu-5.2.0.tgz",
        "igbinary-3.2.16.tgz",
        "imagick-3.8.1.tgz",
        "ioncube_loaders_lin_x86-64_15.5.1.tar.gz",
        "memcached-3.4.0.tgz",
        "mongodb-2.6.0.tgz",
        "msgpack-3.0.1.tgz",
        "redis-6.4.0.tgz",
        "xdebug-3.5.3.tgz",
    ];
    let libraries = [
        "ImageMagick-7.1.2-39.tar.xz",
        AOM,
        AVIF,
        "libmemcached-1.2.0.tar.gz",
        SODIUM,
        "tidy-html5-5.8.0.tar.gz",
    ];
    assert_eq!(names[..1], [PHP]);
    let (extensions_had, libraries_had) = names[1..].split_at(extensions.len());
    assert_eq!(extensions_had, extensions);
    assert_eq!(libraries_had, libraries);
    assert_eq!(
        checked[0].signed_by.as_ref(),
        site.catalogue.versions["8.4"].signed_by.first()
    );
    assert_eq!(
        fs::read_to_string(&checked[0].path).expect("it is read"),
        "the source of PHP"
    );

    // What it leaves is enough for a build without network, from there.
    let offline = Origin::Directory(site.target());
    let again = site.root.join("again");
    assert!(site.obtain_from(&offline, &again).is_ok());
    let leftovers = fs::read_dir(site.target())
        .expect("it is read")
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "part")
        })
        .count();
    assert_eq!(leftovers, 0);
}

#[test]
fn another_file_is_refused() {
    let Some(site) = Site::new("s-changed") else {
        return;
    };
    fs::write(site.file(PHP), "the source of PHP, and a little more").expect("it is written");
    site.refuses("its SHA-256 is");
}

#[test]
fn a_library_that_changed_is_refused() {
    let Some(site) = Site::new("s-library") else {
        return;
    };
    fs::write(site.file(SODIUM), "something else").expect("it is written");
    let answer = site.obtain().expect_err("it has to be refused");
    assert!(
        answer.contains(SODIUM) && answer.contains("its SHA-256 is"),
        "{answer}"
    );
    assert!(!site.target().join(SODIUM).exists());
}

/// Whoever controls the site changes the file, the signature and the keys. The
/// recipe is what does not let it through.
#[test]
fn another_key_with_the_same_name_is_refused() {
    let Some(site) = Site::new("s-stranger") else {
        return;
    };
    site.key("stranger");
    site.sign("stranger", PHP);
    site.publish_keys("stranger");
    site.refuses("who is not in the recipe");
}

#[test]
fn the_signature_of_another_file_is_refused() {
    let Some(site) = Site::new("s-other-file") else {
        return;
    };
    site.sign("manager", SODIUM);
    fs::copy(
        site.file(&format!("{SODIUM}.asc")),
        site.file(&format!("{PHP}.asc")),
    )
    .expect("it is copied");
    site.refuses("the signature is not of this file");
}

#[test]
fn a_key_that_is_not_published_is_refused() {
    let Some(site) = Site::new("s-no-key") else {
        return;
    };
    site.key("stranger");
    site.publish_keys("stranger");
    site.refuses("could not be checked");
}

#[test]
fn a_missing_or_empty_signature_is_refused() {
    let Some(site) = Site::new("s-no-signature") else {
        return;
    };
    fs::write(site.file(&format!("{PHP}.asc")), "").expect("it is written");
    site.refuses("there is no signature");
    fs::remove_file(site.file(&format!("{PHP}.asc"))).expect("it is removed");
    site.refuses(".asc");
}

/// The digest of the recipe is right, and it is still not enough.
#[test]
fn a_file_nobody_signed_is_refused_even_with_the_right_digest() {
    let Some(mut site) = Site::new("s-digest-only") else {
        return;
    };
    fs::write(site.file(PHP), "a file someone put in the recipe").expect("it is written");
    let digest = sha256(&site.file(PHP)).expect("it is read");
    site.catalogue
        .versions
        .get_mut("8.4")
        .expect("8.4 is there")
        .sha256 = digest;
    site.refuses("the signature is not of this file");
}

/// Nobody signs an extension for us: its digest is all there is, and it counts.
#[test]
fn an_extension_that_changed_is_refused() {
    let Some(site) = Site::new("s-extension") else {
        return;
    };
    fs::write(site.file("redis-6.4.0.tgz"), "another one").expect("it is written");
    let origin = Origin::Directory(site.root.join("site"));
    let answer = source::extensions(&site.catalogue, "8.4", &origin, &site.target())
        .expect_err("it has to be refused");
    assert!(
        answer.contains("redis-6.4.0.tgz: refused: its SHA-256 is"),
        "{answer}"
    );
    assert!(!site.target().join("redis-6.4.0.tgz").exists());
}
