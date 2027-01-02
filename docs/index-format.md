# The index

One file says which packages there are, and is enough to know if the ones that
were downloaded are the right ones. The panel reads it; anybody else can too.

There is one for each channel. `testing` has what passed the tests, and `stable`
what a person approved.

## The file

JSON, in UTF-8, up to 8 MiB:

```json
{
  "kind": "xrpanel-php-index",
  "format": 1,
  "channel": "stable",
  "number": 12,
  "created": "2027-01-01T12:00:00Z",
  "expires": "2027-04-01T12:00:00Z",
  "php": [
    {
      "line": "8.5",
      "version": "8.5.14",
      "active_until": "2027-12-31",
      "security_until": "2029-12-31",
      "built_in": ["opcache"],
      "waiting": ["igbinary"]
    }
  ],
  "packages": [
    {
      "name": "xr-php85-gd",
      "version": "8.5.14",
      "release": "1.el10",
      "system": "almalinux-10",
      "arch": "x86_64",
      "kind": "extension",
      "php": "8.5",
      "extension": "gd",
      "group": "images",
      "summary": "Images",
      "default": true,
      "development": false,
      "license": "PHP-3.01 AND ...",
      "needs": ["xr-php85", "xr-lib-libavif"],
      "place": "stable-12",
      "file": "xr-php85-gd-8.5.14-1.el10.x86_64.rpm",
      "size": 123456,
      "sha256": "..."
    }
  ]
}
```

### At the top

| Field | What it says |
| --- | --- |
| `kind`, `format` | What this file is. Read them first: in another `format`, the rest may mean something else |
| `channel` | `testing` or `stable` |
| `number` | One more than the index before it, in the same channel |
| `created`, `expires` | In UTC, always written as above |

### Each PHP line

| Field | What it says |
| --- | --- |
| `line`, `version` | `8.5`, and the version the packages have |
| `active_until`, `security_until` | The last days of bug fixes and of security fixes. The index does not say if they are over: who reads it knows what day it is |
| `built_in` | Extensions that are PHP itself: always there, and nothing to install or to turn off |
| `waiting` | Extensions this line does not have yet |

### Each package

| Field | What it says |
| --- | --- |
| `name`, `version`, `release`, `arch` | As `rpm` shows them |
| `system` | `almalinux-10` |
| `kind` | `base`, `extension`, `library`, or `devel`, that is only for compiling |
| `php` | The PHP line. A library has none: it is for all of them |
| `extension`, `group` | Only in an extension: its name, and where to show it. A `group` you do not know is shown apart |
| `summary`, `license` | One line about it, and its licenses, as an SPDX expression |
| `default` | `true` when it is installed unless someone says otherwise |
| `development` | `true` when it is not for a server with sites |
| `needs` | The packages of this index, in the same system, that have to go with it. What it needs of the system, `dnf` finds |
| `place`, `file` | Where the file is: the directory, which is the channel and the number of the index it was published with, and the name |
| `size`, `sha256` | What the file is |

**There is no address in it.** What comes before `place` is a setting of who reads
the index, so the files can move without anything being signed again. Where they
are today is in [channels.md](channels.md).

A new field may appear without `format` changing: ignore the ones you do not
know. Anything that an old reader would understand wrongly changes `format`.

## Reading it

In this order, and stopping at the first thing that is not right:

1. **The signature**, over the bytes of the file as they came, before anything
   in it is read. See below.
2. `kind` and `format`.
3. `channel` is the one that was asked for.
4. **The dates.** It was made in the past, with one hour for clocks that do not
   agree; it has not expired; and it is not good for longer than its channel
   allows.
5. **The number** is not smaller than the one of the last index that was
   accepted in this channel. With the same number, it is the very same file.
   So keep the last one: without it, an old index looks as good as a new one.
6. The names and the places are only letters, numbers and a few signs, and what each one `needs` is there.
7. **Each file**, after it is downloaded: its name, its size and its SHA-256.

`xr-php` does all of them, without the recipes:

```bash
xr-php check-index index.json --channel stable --trust keys/stable/index.pub \
    --last accepted.json \
    --file xr-php85-gd-8.5.14-1.el10.x86_64.rpm
```

### The signature

It is ed25519, in a file next to the index, `index.json.sig`, with one line: the
name of the key, a space, and the 64 bytes of the signature in base64.

```
php-stable-2027 mIUo...
```

The public keys have the same form, with the 32 bytes of the key. Each channel
has its own, one or two of them: [signing.md](signing.md). A signature of a key
that is not in the list is refused, whatever its name.

The same in Rust is `Index::accept` and `Index::check_file`, in
`crates/xr-php/src/index.rs`.

| Somebody tries to | What stops it |
| --- | --- |
| Change a package, or the index | The digest, and the signature of the index |
| Give back an old index, to bring back a defect that was fixed | The number |
| Go on giving the same index, to hide a fix | The dates |
| Give `testing` to who asked for `stable` | The channel |
| Give a file signed for something else | `kind` |

## For how long it is good

| Channel | Days |
| --- | --- |
| `testing` | 30 |
| `stable` | 90 |

PHP publishes about once a month, and each time there is a new index, so an
index is normally replaced long before. The 90 days are for a month without
anything new and for a person who is away.

**When it expires, nothing that is installed stops.** Who reads it refuses to
install or to update from it, and has to say so. To make it good again, a new
index is published, even with the same packages.

## Making it

```bash
xr-php index --channel testing --packages out/packages \
    --published number-11.json --published number-12.json --into index.json
```

- **What is in it comes from the recipes**, and the digests from the files. A
  package that was not made, and a file that comes from no recipe, are errors.
- **What was published does not change.** A package with a number that is out
  already is the file that is out, even if it was compiled again. The command
  lists the files that are new, and only those are published.
- **So a package that changes has to get a new number**, the `release` of its
  recipe. With the old one, the change would not reach anybody.
- **Going back to older packages** is a new index, with a higher number: the
  recipes go back, and the files are the ones that were published then.

- **The packages are signed first.** Their signature is inside the file, so the
  digest of the file is another after it.

In the CI, every time all the PHP lines are built, `scripts/test-index.sh` does
the whole thing for each system, with keys made for that, and
`tests/packages/index.sh` compares what the index says with what `rpm` says of
each package.
