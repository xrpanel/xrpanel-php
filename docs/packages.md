# The packages

| Package | What is inside |
| --- | --- |
| `xr-php84` | The FPM, the command line and the base extensions |
| `xr-php84-devel` | The headers, `phpize` and `php-config`, to compile extensions |
| `xr-php84-gd` and others | One extension each: [extensions.md](extensions.md) |
| `xr-lib-libsodium` and others | The libraries the system does not have: [libraries.md](libraries.md) |

## The PHP lines

| Line | Bug fixes until | Security fixes until | What is its own |
| --- | --- | --- | --- |
| 8.3 | 2025-12-31 | 2027-12-31 | The argon2 hashes of passwords come with `sodium`, and not with PHP |
| 8.4 | 2026-12-31 | 2028-12-31 | |
| 8.5 | 2027-12-31 | 2029-12-31 | `opcache` is PHP itself: there is no `xr-php85-opcache`, and it cannot be removed |
| 8.6 | 2028-12-31 | 2030-12-31 | `opcache` as in 8.5. PHP is under BSD-3-Clause. Sessions are stricter from the start |

They live side by side, each one in its directory, and a site uses the one it
wants. In 8.6, PHP itself changed three settings of sessions, in the code and in
the `php.ini` it recommends: `use_strict_mode` and `cookie_httponly` are on, and
`cookie_samesite` is `Lax`. We deliver them that way. A site that reads the
cookie of the session in JavaScript, or gets it in a form sent from another
site, has to set them back.

Everything below is about 8.4, and is the same for the others.

## What they promise

- **Everything is under `/opt/xrpanel/php/84`**, except the licenses, in
  `/usr/share/licenses`. The PHP of the system is not touched, and there is no
  `/usr/bin/php`.
- **There are no scripts of installation.** Installing, updating or removing
  installs no unit and starts, reloads and stops nothing. After an update, the
  FPM that is running goes on with the old files until it gets a `SIGUSR2`.
- **Nothing of ours is offered to the system**: no library of these packages is
  used by a program that is not theirs.
- **A `php.ini` someone changed is never overwritten.** An update leaves the new
  one next to it as `php.ini.rpmnew`; a removal keeps the changed one as
  `php.ini.rpmsave`.
- **`iconv` knows all the character sets.** AlmaLinux has most of them in a
  package of its own, `glibc-gconv-extra`, and ours requires it. Without it,
  text or XML in `Windows-1251`, `ISO-8859-2` or `Shift_JIS` stops with an error.
- **The cryptography is the one AlmaLinux accepts.** Signatures with SHA-1, and
  TLS 1.0 and 1.1, are refused in every program of the system, and PHP is no
  exception.
- **The licenses of the code PHP carries inside** are in the base package, which
  every other package requires.
- **`xr-php84(api)`** says the API number, for the extensions that do not come
  with PHP: ours, and the ones made outside this repository.

## The command line and the FPM

Both have the modules of `modules` in `recipes/base.toml`. Only the command
line has `pcntl` and `readline`.

A plain build of PHP gives `pcntl` to the FPM as well. PHP makes two lists of
its static extensions, one for the command line and one without `pcntl` and
`readline`, and links the FPM with the first. Ours links it with the second.

## The configuration

`etc/php.ini` is the one PHP recommends for production, with `enable_dl = Off`:
no site loads an extension by itself. The samples of `php-fpm.conf` are left
out: whoever runs the FPM writes its configuration.

Functions such as `exec` are **not** blocked here. What `php.ini` blocks cannot
be given back by a pool, and it would also stop Composer on the command line.
Blocking them for sites belongs to the configuration of the pools, and is
tested that way: [compatibility.md](compatibility.md).

## The update

The packages only change the files on the disk. An FPM that is running goes on
with the ones it has in memory, the extensions and the `php.ini` too, until it
gets a `SIGUSR2`. So an update is:

1. change all the packages of that PHP, at once;
2. send `SIGUSR2` to each master.

The master starts again with the new files, as the same process and with the
same socket. The same goes for an extension that was put in or taken out, and
for a new version of a library of ours.

**`process_control_timeout` has to be set.** With it, pages that are being made
come to their end before the reload. PHP leaves it at zero, and then they are
cut. A page that takes longer than that time is cut anyway.

`tests/packages/update.sh` does this with eight clients asking without a pause.
When it was written, about 14,500 requests went through an update and eight
reloads: none was lost, and none waited more than 0.1 s. The same test without
`process_control_timeout` lost 35.

## How they are compiled

| What | Why |
| --- | --- |
| `-march=x86-64-v2` | The oldest processor in the recipe of the system |
| Position-independent programs, full RELRO, stack protections, `_FORTIFY_SOURCE=2` | The usual protections of a server program |
| Dates taken from the source | The same recipe gives the same date, whenever it is built |
| `Built by xrpanel` in `php -v` | It says whose build it is. The name of the machine is nowhere |

## How they are tested

On the ordinary system, in a clean container, the base package alone:

- it has no script, no unit and no file out of place;
- it installs, and `php` and `php-fpm` start without a warning;
- the version, the `php.ini` and the directory of modules are the right ones;
- `pcntl` is in the command line and not in the FPM, and nobody has `ffi`;
- `php-fpm -t` accepts a configuration from elsewhere;
- removing it leaves only a `php.ini` that was changed.

In the build image, without network: `devel` compiles a small extension
(`tests/packages/sample/`), and PHP loads it.

The update is tested with an FPM at work: see above. The packages to update to
are the same ones with the next number and a mark in `php.ini`
(`tests/packages/repack.sh`).

**All the PHPs in one system** (`tests/packages/together.sh`): each one shows
the same version, configuration and modules as when it was alone, with one copy
of our libraries for all. One FPM of each is up at the same time and answers a
page. Then one PHP is removed, and the FPMs of the others go on.

**The tests of PHP itself** (`tests/packages/php-tests.sh`), against the
installed packages. What runs, what does not and why is in [ci.md](ci.md).

The extensions have tests of their own: [extensions.md](extensions.md).

The commands are in `tests/packages/`.
