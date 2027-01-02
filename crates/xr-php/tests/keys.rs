//! The signature of the index: only of these bytes, only of a key somebody
//! believes, and before anything in the file is read.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use time::OffsetDateTime;
use xr_php::index::{Channel, Index, Reader, Refusal};
use xr_php::keys::{SigningKey, Trusted};

fn key(name: &str) -> SigningKey {
    SigningKey::new(name).expect("a key is made").0
}

fn trusted(keys: &[&SigningKey]) -> Trusted {
    let lines: Vec<String> = keys.iter().map(|key| key.public()).collect();
    Trusted::read(&lines.concat()).expect("they are public keys")
}

#[test]
fn what_it_signed_is_good_and_nothing_else_is() {
    let key = key("php-stable-2027");
    let trusted = trusted(&[&key]);
    let signature = key.sign(b"the index");
    assert_eq!(
        trusted.verify(b"the index", &signature),
        Ok("php-stable-2027")
    );
    for other in [&b"the indeX"[..], b"the index ", b"the index\n", b""] {
        assert_eq!(
            trusted.verify(other, &signature),
            Err("the signature of php-stable-2027 is not of this file".to_owned())
        );
    }
}

/// The name proves nothing: anybody can make a key with the same one.
#[test]
fn a_key_nobody_believes() {
    let ours = key("php-stable-2027");
    let same_name = key("php-stable-2027");
    let trusted = trusted(&[&ours]);
    assert!(trusted.verify(b"x", &same_name.sign(b"x")).is_err());
    assert_eq!(
        trusted.verify(b"x", &key("php-stable-2028").sign(b"x")),
        Err("nobody here believes the key php-stable-2028".to_owned())
    );
}

/// The old one and the next one, while everybody gets to know the next.
#[test]
fn two_keys_at_the_same_time() {
    let (old, next) = (key("php-stable-2027"), key("php-stable-2028"));
    let both = trusted(&[&old, &next]);
    assert_eq!(both.verify(b"x", &old.sign(b"x")), Ok("php-stable-2027"));
    assert_eq!(both.verify(b"x", &next.sign(b"x")), Ok("php-stable-2028"));
    assert!(both.shares_a_key_with(&trusted(&[&next])));
    assert!(!trusted(&[&old]).shares_a_key_with(&trusted(&[&next])));
}

#[test]
fn what_is_not_a_signature() {
    let key = key("php-stable-2027");
    let trusted = trusted(&[&key]);
    let good = key.sign(b"x");
    let base64 = good.trim_end().split_once(' ').expect("it has two parts").1;
    for bad in [
        String::new(),
        base64.to_owned(),
        "php-stable-2027 ".to_owned(),
        format!("php-stable-2027 {}", &base64[..40]),
        format!("{good}{good}"),
        format!("../x {base64}"),
        "<html>".to_owned(),
    ] {
        assert_eq!(
            trusted.verify(b"x", &bad),
            Err("the signature is not a name and a signature".to_owned()),
            "{bad:?}"
        );
    }
}

#[test]
fn lists_of_keys_that_are_not_good() {
    let (one, two, three) = (key("php-a"), key("php-b"), key("php-c"));
    let read = |text: &str| Trusted::read(text).expect_err("it is refused");
    assert_eq!(read(""), "there are 0 keys, and not 1 or 2");
    assert_eq!(
        read("# only a comment\n"),
        "there are 0 keys, and not 1 or 2"
    );
    let all = [&one, &two, &three].map(SigningKey::public).concat();
    assert_eq!(read(&all), "there are 3 keys, and not 1 or 2");
    assert_eq!(
        read(&one.public().repeat(2)),
        "the key php-a is there twice"
    );
    // The same key under two names, too.
    let renamed = one.public().replace("php-a", "php-z");
    assert_eq!(
        read(&format!("{}{renamed}", one.public())),
        "the key php-z is there twice"
    );
    assert!(read("php-a abc").ends_with("is not a public key"));
}

#[test]
fn the_file_of_a_private_key() {
    let (key, text) = SigningKey::new("php-testing-2027").expect("a key is made");
    let again = SigningKey::read(&text).expect("it is the same key");
    assert_eq!(again.public(), key.public());
    // What a log would show.
    let secret = text.lines().last().expect("it has lines").split_at(20).1;
    assert!(!format!("{again:?}").contains(secret));
    for (bad, why) in [
        ("", "the private key has no pkcs8="),
        ("key_id=x\npkcs8=!", "the private key is not in base64"),
        (
            "key_id=x\npkcs8=AAAA",
            "the private key is not one of ed25519",
        ),
    ] {
        assert_eq!(SigningKey::read(bad).expect_err("it is refused"), why);
    }
    for name in ["", "Php", "a b", "../x", "-x"] {
        assert!(SigningKey::new(name).is_err(), "{name:?}");
    }
}

/// Nothing of a file nobody signed is read: not even to say what is wrong.
#[test]
fn the_signature_comes_first() {
    let key = key("php-stable-2027");
    let trusted = trusted(&[&key]);
    let reader = Reader {
        channel: Channel::Stable,
        trusted: &trusted,
        last: None,
        now: OffsetDateTime::UNIX_EPOCH,
    };
    let text = b"not an index at all";
    assert!(matches!(
        Index::accept(text, "", reader),
        Err(Refusal::Signature(_))
    ));
    assert!(matches!(
        Index::accept(text, &key.sign(text), reader),
        Err(Refusal::NotAnIndex(_))
    ));
}

/// The ones everybody knows, in `keys/`.
#[test]
fn the_keys_of_this_repository() {
    let read = |channel: Channel| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../keys")
            .join(channel.to_string())
            .join("index.pub");
        let trusted = Trusted::read(&fs::read_to_string(path).expect("it is there"))
            .expect("they are public keys");
        for name in trusted.names() {
            assert!(name.starts_with(&xr_php::keys::prefix(channel)), "{name}");
        }
        trusted
    };
    assert!(!read(Channel::Testing).shares_a_key_with(&read(Channel::Stable)));
}

fn directory(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("keys")
        .join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).expect("the old one goes away");
    }
    fs::create_dir_all(&directory).expect("it is made");
    directory
}

/// A key that is there is never written over: it may be the only copy.
#[test]
fn the_program_makes_a_key_only_once() {
    let directory = directory("once");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_xr-php"))
            .args(["new-key", "--name", "php-stable-2027"])
            .args(["--private", "private", "--public", "public"])
            .current_dir(&directory)
            .output()
            .expect("it runs")
    };
    let first = run();
    assert!(first.status.success());
    let private = fs::read_to_string(directory.join("private")).expect("it is there");
    let mode = fs::metadata(directory.join("private"))
        .expect("it is there")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    let shown = String::from_utf8(first.stdout).expect("it is text");
    assert_eq!(
        shown,
        fs::read_to_string(directory.join("public")).expect("it is there")
    );
    // What is shown is only the public one.
    let secret = private.lines().last().expect("it has lines");
    assert!(!shown.contains(&secret["pkcs8=".len()..][..40]));
    assert!(!run().status.success());
    assert_eq!(
        fs::read_to_string(directory.join("private")).expect("it is there"),
        private
    );
}

/// The key of `testing` is always at hand, so it must not be able to sign what
/// is for `stable`.
#[test]
fn the_program_signs_only_with_the_key_of_the_channel() {
    let directory = directory("channel");
    let index = directory.join("index.json");
    fs::write(
        &index,
        r#"{"kind":"xrpanel-php-index","format":1,"channel":"stable","number":1,
            "created":"2027-01-01T12:00:00Z","expires":"2027-04-01T12:00:00Z","php":[],
            "packages":[{"name":"xr-lib-x","version":"1","release":"1","system":"almalinux-10",
            "arch":"x86_64","kind":"library","summary":"x","default":false,"development":false,
            "license":"MIT","needs":[],"place":"stable-1","file":"xr-lib-x-1-1.x86_64.rpm","size":1,
            "sha256":"0000000000000000000000000000000000000000000000000000000000000000"}]}"#,
    )
    .expect("it is written");
    let sign = |name: &str, known: bool| {
        let (key, private) = SigningKey::new(name).expect("a key is made");
        let (other, _) = SigningKey::new(name).expect("a key is made");
        let public = if known { &key } else { &other }.public();
        fs::write(directory.join("public"), public).expect("it is written");
        let output = Command::new(env!("CARGO_BIN_EXE_xr-php"))
            .args(["sign-index", "index.json", "--trust", "public"])
            .env("XR_INDEX_KEY", private)
            .current_dir(&directory)
            .output()
            .expect("it runs");
        let said = String::from_utf8(output.stderr).expect("it is text");
        (output.status.success(), said)
    };
    let (good, said) = sign("php-testing-2027", true);
    assert!(!good && said.contains("is not of stable"), "{said}");
    let (good, said) = sign("php-stable-2027", false);
    assert!(!good && said.contains("is not of this file"), "{said}");
    assert!(!directory.join("index.json.sig").exists());
    let (good, said) = sign("php-stable-2027", true);
    assert!(good, "{said}");
    assert!(directory.join("index.json.sig").exists());
}
