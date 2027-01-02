//! The index: who makes it cannot forget a package nor change one that is out,
//! and who reads it refuses everything that is not what it says.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use time::{Duration, OffsetDateTime};
use xr_php::Catalogue;
use xr_php::index::{Channel, Index, Reader, Refusal};
use xr_php::index_build::{Made, Making, make};
use xr_php::keys::{SigningKey, Trusted};
use xr_php::packages::packages;
use xr_php::recipe::System;

/// 1 January 2027, at noon.
fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_798_804_800).expect("it is a date")
}

fn recipes() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes")
}

/// The recipes, and a file with the name of each package they make.
struct Site {
    catalogue: Catalogue,
    files: PathBuf,
}

impl Site {
    fn new(name: &str) -> Self {
        let files = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("index")
            .join(name);
        if files.exists() {
            fs::remove_dir_all(&files).expect("the old files go away");
        }
        let site = Self {
            catalogue: Catalogue::read(&recipes()).expect("the recipes are read"),
            files,
        };
        site.write_all("first");
        site
    }

    fn names(&self) -> BTreeSet<(String, String)> {
        let mut names = BTreeSet::new();
        for system in self.catalogue.systems.values() {
            for version in self.catalogue.versions.values() {
                for package in packages(&self.catalogue, version, system) {
                    let file = format!("{}-{}.{}.rpm", package.name, package.version, system.arch);
                    names.insert((system.id.clone(), file));
                }
            }
        }
        names
    }

    /// As if everything had been compiled. Each time, something in the files is
    /// not the same.
    fn write_all(&self, time: &str) {
        for (system, file) in self.names() {
            self.write(&system, &file, &format!("{file}, {time}"));
        }
    }

    fn write(&self, system: &str, file: &str, text: &str) -> PathBuf {
        let directory = self.files.join(system);
        fs::create_dir_all(&directory).expect("the directory is made");
        fs::write(directory.join(file), text).expect("the file is written");
        directory.join(file)
    }

    fn make(&self, channel: Channel, published: &[Index]) -> Result<Made, Vec<String>> {
        let systems: Vec<&System> = self.catalogue.systems.values().collect();
        make(Making {
            catalogue: &self.catalogue,
            systems: &systems,
            channel,
            files: &self.files,
            published,
            now: now(),
        })
    }

    fn index(&self) -> Index {
        self.make(Channel::Stable, &[])
            .expect("nothing is missing")
            .index
    }
}

/// The key of the index, and who believes it.
fn signer() -> &'static (SigningKey, Trusted) {
    static SIGNER: OnceLock<(SigningKey, Trusted)> = OnceLock::new();
    SIGNER.get_or_init(|| {
        let (key, _) = SigningKey::new("php-stable-test").expect("a key is made");
        let trusted = Trusted::read(&key.public()).expect("it is a public key");
        (key, trusted)
    })
}

/// Every index here is signed by the right key: what refuses it is something
/// else. The tests of the signature are in `keys.rs`.
fn accept(text: &[u8], reader: Reader<'_>) -> Result<Index, Refusal> {
    Index::accept(text, &signer().0.sign(text), reader)
}

fn reader(last: Option<&[u8]>) -> Reader<'_> {
    Reader {
        channel: Channel::Stable,
        trusted: &signer().1,
        last,
        now: now(),
    }
}

/// What a reader says of an index that was changed.
fn refused(index: &Index, change: impl FnOnce(&mut Index)) -> String {
    let mut changed = index.clone();
    change(&mut changed);
    accept(changed.text().as_bytes(), reader(None))
        .expect_err("it is refused")
        .to_string()
}

const GD: &str = "xr-php84-gd-8.4.29-1.el10.x86_64.rpm";

#[test]
fn it_has_every_package_of_the_recipes() {
    let site = Site::new("complete");
    let made = site
        .make(Channel::Testing, &[])
        .expect("nothing is missing");
    let names: BTreeSet<(String, String)> = made
        .index
        .packages
        .iter()
        .map(|entry| (entry.system.clone(), entry.file.clone()))
        .collect();
    assert_eq!(names, site.names());
    // The first time, everything is new.
    assert_eq!(made.new.len(), names.len());
    assert_eq!(made.index.number, 1);
    for entry in &made.index.packages {
        let path = site.files.join(&entry.system).join(&entry.file);
        made.index.check_file(&path).expect("it is the one");
    }
}

/// What a screen needs to show the extensions, and what a server needs to
/// install them.
#[test]
fn what_it_says_of_an_extension() {
    let index = Site::new("extension").index();
    let text = index.text();
    for line in [
        r#""extension": "gd""#,
        r#""group": "images""#,
        r#""kind": "extension""#,
        r#""php": "8.4""#,
        r#""release": "1.el10""#,
    ] {
        assert!(text.contains(line), "{line}");
    }
    let gd = index.entry(GD).expect("it is there");
    assert_eq!(gd.needs, ["xr-php84", "xr-lib-libavif"]);
    assert!(gd.default && !gd.development);
    let xdebug = index
        .entry("xr-php84-xdebug-3.5.3-1.el10.x86_64.rpm")
        .expect("it is there");
    assert!(xdebug.development);
    assert_eq!(xdebug.license, "Xdebug-1.03");
    let newest = index.php.last().expect("there is one");
    assert_eq!(newest.built_in, ["opcache"]);
    assert!(newest.waiting.contains(&"ioncube".to_owned()));
}

/// The address is a setting of who reads it: changing the place the files are in
/// does not undo what was signed.
#[test]
fn it_has_no_address() {
    assert!(!Site::new("address").index().text().contains("://"));
}

#[test]
fn what_was_not_made_and_what_nobody_asked_for() {
    let site = Site::new("missing");
    fs::remove_file(site.files.join("almalinux-10").join(GD)).expect("it was there");
    site.write(
        "almalinux-9",
        "xr-php84-ffi-8.4.29-1.el9.x86_64.rpm",
        "anything",
    );
    assert_eq!(
        site.make(Channel::Testing, &[]),
        Err(vec![
            format!("{GD} was not made"),
            "xr-php84-ffi-8.4.29-1.el9.x86_64.rpm comes from no recipe".to_owned(),
        ])
    );
}

/// The same number is the same file for everybody, and only a package with a
/// new number is published.
#[test]
fn what_is_out_does_not_change() {
    let mut site = Site::new("again");
    let first = site.index();
    site.write_all("second");
    let again = site
        .make(Channel::Stable, std::slice::from_ref(&first))
        .expect("nothing is missing");
    assert_eq!(again.new, Vec::<PathBuf>::new());
    assert_eq!(again.index.packages, first.packages);
    assert_eq!(again.index.number, 2);

    // Redis gets a fix, and the file that is out is not even needed here.
    fs::remove_dir_all(&site.files).expect("they were there");
    let redis = site
        .catalogue
        .extensions
        .get_mut("redis")
        .and_then(|redis| redis.outside.as_mut())
        .expect("it is from outside");
    redis.release = 2;
    for (system, file) in site.names() {
        if file.contains("-redis-") {
            site.write(&system, &file, "fixed");
        }
    }
    let fixed = site
        .make(Channel::Stable, &[again.index.clone(), first])
        .expect("nothing is missing");
    let changed = site.catalogue.versions.len() * site.catalogue.systems.len();
    assert_eq!(fixed.new.len(), changed);
    assert_eq!(fixed.index.number, 3);
    // Each file stays where it was published.
    let place = |file: &str| &fixed.index.entry(file).expect("it is there").place;
    assert_eq!(place("xr-php84-redis-6.4.0-2.el9.x86_64.rpm"), "stable-3");
    assert_eq!(place(GD), "stable-1");
}

/// Going back is one more index: the old files, and a higher number.
#[test]
fn going_back() {
    let mut site = Site::new("back");
    let good = site.index();
    let version = site.catalogue.versions.get_mut("8.4").expect("it is there");
    version.release = 2;
    fs::remove_dir_all(&site.files).expect("they were there");
    site.write_all("a bad one");
    let bad = site
        .make(Channel::Stable, std::slice::from_ref(&good))
        .expect("nothing is missing")
        .index;
    assert!(bad.entry(GD).is_none());

    let version = site.catalogue.versions.get_mut("8.4").expect("it is there");
    version.release = 1;
    fs::remove_dir_all(&site.files).expect("they were there");
    fs::create_dir_all(&site.files).expect("it is made");
    let back = site
        .make(Channel::Stable, &[good.clone(), bad.clone()])
        .expect("everything is out already");
    assert_eq!(back.new, Vec::<PathBuf>::new());
    assert_eq!(back.index.packages, good.packages);
    assert_eq!(back.index.number, 3);
    let last = bad.text();
    accept(back.index.text().as_bytes(), reader(Some(last.as_bytes())))
        .expect("who had the bad one accepts it");
}

#[test]
fn what_was_published_has_to_make_sense() {
    let site = Site::new("published");
    let stable = site.index();
    let mut other = stable.clone();
    other.packages[0].sha256 = "0".repeat(64);
    let file = &other.packages[0].file;
    assert_eq!(
        site.make(Channel::Stable, &[stable.clone(), other.clone()]),
        Err(vec![format!("{file} was published as two files")])
    );
    let problems = site
        .make(Channel::Testing, std::slice::from_ref(&stable))
        .expect_err("it is of the other channel");
    assert_eq!(
        problems,
        ["the index number 1 is of stable, and this one is of testing"]
    );
    let mut later = stable;
    later.created = "2027-01-02T12:00:00Z".to_owned();
    assert_eq!(
        site.make(Channel::Stable, &[later]),
        Err(vec![
            "the index number 1 was made on 2027-01-02T12:00:00Z, after this one".to_owned()
        ])
    );
}

#[test]
fn a_good_one_is_accepted() {
    let index = Site::new("good").index();
    assert_eq!(index.created, "2027-01-01T12:00:00Z");
    assert_eq!(index.expires, "2027-04-01T12:00:00Z");
    let text = index.text();
    assert_eq!(
        accept(text.as_bytes(), reader(None)).expect("it is good"),
        index
    );
    // The same one, downloaded again.
    accept(text.as_bytes(), reader(Some(text.as_bytes()))).expect("it is the same");
}

#[test]
fn one_of_the_other_channel() {
    let site = Site::new("channel");
    let testing = site
        .make(Channel::Testing, &[])
        .expect("nothing is missing");
    assert_eq!(
        accept(testing.index.text().as_bytes(), reader(None)),
        Err(Refusal::Channel {
            expected: Channel::Stable,
            found: Channel::Testing
        })
    );
}

#[test]
fn one_that_is_no_longer_good() {
    let index = Site::new("expired").index();
    let text = index.text();
    let after = |days: i64, seconds: i64| Reader {
        now: now() + Duration::days(days) + Duration::seconds(seconds),
        ..reader(None)
    };
    accept(text.as_bytes(), after(90, -1)).expect("it is the last second");
    assert_eq!(
        accept(text.as_bytes(), after(90, 0)),
        Err(Refusal::Expired("2027-04-01T12:00:00Z".to_owned()))
    );
    // The clocks of two computers are never the same.
    accept(text.as_bytes(), after(0, -3600)).expect("it is only an hour");
    assert_eq!(
        accept(text.as_bytes(), after(0, -3601))
            .expect_err("it is too much")
            .to_string(),
        "it says it was made on 2027-01-01T12:00:00Z, that has not come yet"
    );
}

#[test]
fn dates_that_are_not_right() {
    let index = Site::new("dates").index();
    for expires in ["2027-04-01T12:00:01Z", "2027-01-01T12:00:00Z"] {
        assert_eq!(
            refused(&index, |index| index.expires = expires.to_owned()),
            format!("it is good from 2027-01-01T12:00:00Z to {expires}, and stable allows 90 days")
        );
    }
    for created in ["yesterday", "2027-01-01", "2027-01-01T09:00:00-03:00"] {
        assert_eq!(
            refused(&index, |index| index.created = created.to_owned()),
            format!("{created:?} is not a date such as 2027-01-01T12:00:00Z")
        );
    }
}

/// An old index still has a good signature: the number is what gives it away.
#[test]
fn one_that_is_older_than_the_last() {
    let site = Site::new("older");
    let first = site.index();
    let second = site
        .make(Channel::Stable, std::slice::from_ref(&first))
        .expect("nothing is missing")
        .index;
    let last = second.text();
    assert_eq!(
        accept(first.text().as_bytes(), reader(Some(last.as_bytes()))),
        Err(Refusal::Older { last: 2, found: 1 })
    );
    let mut other = second;
    other.packages[0].size += 1;
    assert_eq!(
        accept(other.text().as_bytes(), reader(Some(last.as_bytes()))),
        Err(Refusal::SameNumber(2))
    );
}

#[test]
fn what_is_not_an_index() {
    let index = Site::new("format").index();
    let text = index.text();
    assert_eq!(
        Index::parse(text.replace("\"format\": 1", "\"format\": 2").as_bytes()),
        Err(Refusal::Format(2))
    );
    assert_eq!(
        refused(&index, |index| index.kind = "xrpanel-release".to_owned()),
        "it is not an index: it says it is \"xrpanel-release\""
    );
    let large = vec![b' '; xr_php::index::MAX_BYTES + 1];
    for other in [&b""[..], b"{}", b"<html>", &text.as_bytes()[..400], &large] {
        assert!(matches!(Index::parse(other), Err(Refusal::NotAnIndex(_))));
    }
    // A field that came later does not stop who does not know it.
    let newer = text.replace("\"number\": 1", "\"number\": 1, \"news\": true");
    assert_eq!(Index::parse(newer.as_bytes()), Ok(index));
}

/// These names become names of files and arguments of commands, in a server and
/// as root.
#[test]
fn names_that_are_not_names() {
    let index = Site::new("names").index();
    for name in [
        "../../etc/cron.d/x",
        "--installroot",
        "xr-php84 x",
        "xr-php84\n",
        "nginx",
    ] {
        let why = refused(&index, |index| {
            let entry = &mut index.packages[0];
            entry.name = name.to_owned();
            entry.file = entry.file_name();
        });
        assert!(why.ends_with("is not the name of a package"), "{why}");
    }
    let why = refused(&index, |index| {
        index.packages[0].file = "xr-php84.rpm".to_owned();
    });
    assert_eq!(why, "\"xr-php84.rpm\" is not the name of a package");
    for place in ["", "..", "a/b", "https:"] {
        let why = refused(&index, |index| index.packages[0].place = place.to_owned());
        assert!(
            why.ends_with("is not the name of a package"),
            "{place}: {why}"
        );
    }
}

type Change<'a> = dyn Fn(&mut Index) + 'a;

#[test]
fn what_does_not_add_up() {
    let index = Site::new("content").index();
    let gd = index
        .packages
        .iter()
        .position(|entry| entry.file == GD)
        .expect("it is there");
    let cases: [(&str, &Change); 7] = [
        ("the numbers start at 1", &|index| index.number = 0),
        ("it has no packages", &|index| index.packages.clear()),
        (
            "xr-php84-gd-8.4.29-1.el10.x86_64.rpm has no size, or no SHA-256",
            &|index| index.packages[gd].size = 0,
        ),
        (
            "xr-php84-gd-8.4.29-1.el10.x86_64.rpm has no size, or no SHA-256",
            &|index| index.packages[gd].sha256 = "A".repeat(64),
        ),
        (
            "xr-php84-gd-8.4.29-1.el10.x86_64.rpm is there twice",
            &|index| {
                let again = index.packages[gd].clone();
                index.packages.push(again);
            },
        ),
        (
            "xr-php84-gd-8.4.29-1.el10.x86_64.rpm is for PHP 7.4, that is not there",
            &|index| index.packages[gd].php = Some("7.4".to_owned()),
        ),
        (
            "xr-php84-gd-8.4.29-1.el10.x86_64.rpm needs xr-php84-gmagick, that is not there",
            &|index| index.packages[gd].needs = vec!["xr-php84-gmagick".to_owned()],
        ),
    ];
    for (expected, change) in cases {
        assert_eq!(refused(&index, change), expected);
    }
}

#[test]
fn a_file_that_is_not_the_one_in_it() {
    let site = Site::new("files");
    let index = site.index();
    let original = format!("{GD}, first");
    let changed = site.write("almalinux-10", GD, &original.replace("first", "fir5t"));
    let why = index.check_file(&changed).expect_err("it changed");
    assert!(why.to_string().contains("its SHA-256 is "), "{why}");
    let larger = site.write("almalinux-10", GD, &format!("{original}!"));
    let why = index.check_file(&larger).expect_err("it changed");
    assert!(
        why.to_string().contains(" bytes, and the index says "),
        "{why}"
    );
    let other = site.write("almalinux-10", "xr-php84-ffi.rpm", "anything");
    assert_eq!(
        index.check_file(&other),
        Err(Refusal::File(
            "xr-php84-ffi.rpm: the index does not have it".to_owned()
        ))
    );
}

/// To make the next index, the ones of before are read again. By then they may
/// have expired, but it still matters who signed them.
#[test]
fn one_of_the_past() {
    let (key, trusted) = signer();
    let mut index = Site::new("past").index();
    index.created = "2020-01-01T00:00:00Z".to_owned();
    index.expires = "2020-01-02T00:00:00Z".to_owned();
    let text = index.text();
    let read =
        |signature: &str, channel| Index::of_the_past(text.as_bytes(), signature, channel, trusted);
    let good = key.sign(text.as_bytes());
    assert_eq!(read(&good, Channel::Stable), Ok(index));
    assert!(matches!(
        read(&good, Channel::Testing),
        Err(Refusal::Channel { .. })
    ));
    assert!(matches!(
        read(&key.sign(b"another"), Channel::Stable),
        Err(Refusal::Signature(_))
    ));
}

/// Who downloads an index has neither the recipes nor anything else of ours.
#[test]
fn the_program_reads_one_without_the_recipes() {
    let site = Site::new("program");
    let directory = site.files.join("elsewhere");
    fs::create_dir_all(&directory).expect("it is made");
    let run = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_xr-php"))
            .args(arguments)
            .current_dir(&directory)
            .env(
                "XR_INDEX_KEY",
                fs::read_to_string(directory.join("private")).unwrap_or_default(),
            )
            .output()
            .expect("it runs");
        let text = if output.status.success() {
            output.stdout
        } else {
            output.stderr
        };
        (
            output.status.success(),
            String::from_utf8(text).expect("it is text"),
        )
    };
    let recipes = recipes();
    let recipes = recipes.to_str().expect("it is text");
    let (good, new) = run(&[
        "index",
        "--recipes",
        recipes,
        "--channel",
        "testing",
        "--packages",
        "..",
        "--into",
        "index.json",
    ]);
    assert!(good, "{new}");
    assert_eq!(new.lines().count(), site.names().len());

    let (good, public) = run(&[
        "new-key",
        "--name",
        "php-testing-test",
        "--private",
        "private",
        "--public",
        "public",
    ]);
    assert!(good && public.starts_with("php-testing-test "), "{public}");
    let (good, said) = run(&[
        "check-index",
        "index.json",
        "--trust",
        "public",
        "--channel",
        "testing",
    ]);
    assert!(!good && said.contains("index.json.sig"), "{said}");
    let (good, said) = run(&["sign-index", "index.json", "--trust", "public"]);
    assert!(good, "{said}");

    let gd = format!("../almalinux-10/{GD}");
    let check = [
        "check-index",
        "index.json",
        "--trust",
        "public",
        "--channel",
        "testing",
        "--file",
        &gd,
    ];
    let (good, said) = run(&check);
    assert!(
        good && said.starts_with("index: ok (testing, number 1, "),
        "{said}"
    );
    site.write("almalinux-10", GD, "another");
    let (good, said) = run(&check);
    assert!(!good && said.contains("refused: "), "{said}");
    let (good, said) = run(&[
        "check-index",
        "index.json",
        "--trust",
        "public",
        "--channel",
        "stable",
    ]);
    assert!(
        !good && said.contains("it is of testing, and not of stable"),
        "{said}"
    );
    let (good, shown) = run(&["show-index", "index.json"]);
    assert!(good && shown.contains(&format!("{GD}|xr-php84-gd|8.4.29|1.el10|x86_64|")));
}
