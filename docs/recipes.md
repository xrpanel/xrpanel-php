# The recipes

A recipe says **what** a package is; the tool knows **how** to build it. There
is one file for each thing, and a package is what comes out of crossing them:
correcting one file corrects every package that uses it.

```
recipes/
  base.toml                what every PHP version has
  versions/8.4.toml        one PHP line, at one exact version
  extensions/gd.toml       one package of extensions
  libraries/libsodium.toml a library the base system does not have
  systems/almalinux-10.toml a system we make packages for
```

## Checking

```bash
make recipes   # checks every recipe
make list      # shows the packages they make
```

Every problem comes out at once, each with its file. `make test` runs the same
check, and one test for each rule.

## The files

A field that is not in these tables is an error: a typing mistake must not turn
into something silently ignored.

### `base.toml`

| Field | What it says |
| --- | --- |
| `configure` | Options of PHP's `configure`. The first is `--disable-all`: PHP turns nothing on by itself |
| `modules` | What the command line **and** the FPM show |
| `cli_only` | What only the command line has |
| `ini` | Settings of `php.ini` that are not the ones PHP recommends for production. `enable_dl` has to be `Off` |
| `requires` | What PHP uses of the system and `rpm` does not find by reading the programs, for each system family |
| `devel` | What the package to compile extensions requires, for each system family |
| `tools` | The compiler and the programs every build uses, for each system family |
| `build` | What to install to compile it, for each system family |

### `versions/<line>.toml`

| Field | What it says |
| --- | --- |
| `line`, `version` | `8.4` and `8.4.29`. Only stable versions |
| `release` | The number of the package, from 1. It goes up when the same version is packed again |
| `source`, `sha256` | The file at php.net and its digest |
| `signed_by` | The fingerprints of the release managers who may sign it |
| `api` | The API number of the extensions |
| `license` | The licenses of the code in the source |
| `always` | The modules that are PHP itself, and nothing turns on or off |
| `active_until`, `security_until` | The end of the bug fixes and of the security fixes |
| `configure` | Options of `configure` that not every line has |
| `built_in` | Extensions that are part of PHP itself in this line, and get no package. From 8.5 on, `opcache` |
| `waiting` | Extensions we offer, or will, whose authors have no stable version for this line |

### `extensions/<name>.toml`

| Field | What it says |
| --- | --- |
| `name`, `summary`, `group` | The name of the package, and how it is shown |
| `default` | Is it installed unless someone says otherwise? |
| `for_production` | `false` when it is only for who is writing a site. `make list` marks it, and it cannot be there by default |
| `php` | The PHP lines that have it |
| `configure` | Options of `configure` |
| `modules` | The `.so` files inside, with the order they are loaded in. `zend = true` for a Zend extension, `shown` when PHP shows another name, and `shown_as_zend` when its list of Zend extensions has yet another |
| `needs` | Other extension packages |
| `libraries` | Libraries of ours |
| `build` | What to install to compile it, for each system family |

An extension that does not come with PHP has one more part, `[outside]`:

| Field | What it says |
| --- | --- |
| `version`, `release` | Its own. Only stable versions |
| `source`, `sha256`, `license`, `license_files` | The file, at pecl.php.net, its digest and its license |
| `prebuilt` | Only for `ioncube`, whose author does not give the code: the module of each PHP line, inside `source`. Nothing is compiled: see [extensions.md](extensions.md#ioncube) |
| `license_headers`, `notices` | The licenses of the code of others inside it: files that say theirs at the top, and texts the source should bring and does not |
| `advisories` | Where its security fixes are announced |
| `tests` | Can the tests its authors wrote run with nothing but PHP? |
| `without_tests` | The ones that do not run, each one with the reason |
| `with` | Other extensions from outside it uses in the PHP lines that have them, and the options for that |

### `libraries/<name>.toml`

| Field | What it says |
| --- | --- |
| `name`, `version`, `release` | As above; a library has its own version |
| `summary` | One line saying what it is |
| `source`, `sha256`, `license` | The file, its digest and its license |
| `license_files`, `notices` | The texts of the license, inside the source, and the ones of others that are only among its code |
| `tool`, `configure` | `autotools` or `cmake`, and the options for it |
| `directory` | The one inside the source, when it is not `<name>-<version>` |
| `tests` | `false` when its own tests cannot run. Only `autotools` has them |
| `policy` | What ImageMagick accepts. It goes inside the library: see [libraries.md](libraries.md#imagemagick) |
| `needs` | Other libraries of ours |
| `sonames` | The names inside, `libsodium.so.26`: see [libraries.md](libraries.md) |
| `build` | What to install to compile it, for each system family |
| `advisories` | Where its security fixes are announced. Whoever adds a library takes on following that page |

### `systems/<id>.toml`

| Field | What it says |
| --- | --- |
| `id`, `family`, `release` | `almalinux-10`, `almalinux` and `10` |
| `tag`, `arch` | The end of the package version, `el10`, and the architecture |
| `processor` | The oldest processor the packages run on |
| `libdir` | Where the system keeps its libraries |
| `build_image`, `build_platform` | The image that compiles, pinned by digest |
| `test_image` | The image that tests: the system the servers have |

## Names and paths

They are in `crates/xr-php/src/layout.rs`, and not in the recipes: programs
outside this repository depend on them, so they do not change.

| What | PHP 8.4 |
| --- | --- |
| Base package | `xr-php84` |
| An extension | `xr-php84-gd` |
| To compile extensions | `xr-php84-devel` |
| A library of ours | `xr-lib-libsodium` |
| Everything is under | `/opt/xrpanel/php/84` |
| FPM and command line | `sbin/php-fpm` and `bin/php` |
| Configuration | `etc/php.ini` and `etc/php.d/` |

## What is never built

Sites run with functions such as `exec` blocked, and some extensions give a way
around that. The list is in `crates/xr-php/src/forbidden.rs`:

| Extension | Why |
| --- | --- |
| `ffi` | Calls functions of the system directly, past the blocked functions |
| `uopz`, `runkit7`, `componere` | Change functions and classes while PHP runs |
| `dl_test`, `zend_test` | Are for testing PHP itself |
| `pcntl`, outside the command line | Starts and controls processes |

The check looks at the name of the package, at the modules inside it and at the
options of `configure`, so changing the name does not get one through.

The same file has the parts of allowed extensions that are never built, such as
the encryption of the client in `mongodb`. Their authors turn them on, so the
recipe has to say `=no`: [extensions.md](extensions.md).

## The rules

- The name inside a file is the name of the file.
- Every download is `https` and has its SHA-256; every image has its digest.
- Every PHP line offers the first twelve extensions: `opcache`, `mysqlnd`,
  `pdo`, `gd`, `intl`, `mbstring`, `xml`, `zip`, `curl`, `bcmath`, `soap` and
  `sodium`.
- An extension points only to PHP lines, extensions and libraries that exist,
  and never to itself through others.
- An extension from outside is loaded after the ones it uses.
- One that comes ready is of the short list in `crates/xr-php/src/prebuilt.rs`,
  from the address in it, with one module for each PHP line. It is loaded before
  every other, and is never there by default.
- A line that does not have an extension says why: it is in `built_in` or in
  `waiting`. A recipe that forgets a line fails.
- Only finished versions: `8.6.0RC1`, a beta or a development version is refused.
- A module is in one package only.
- Paths are not options: `--prefix` and the like are decided by the layout.
- Options and package names are plain words: they reach a shell.
