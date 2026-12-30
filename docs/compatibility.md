# Next to the others, and inside a site

Two questions a server asks before it takes a new PHP: does it disturb the ones
that are there, and is a site still kept from what it may not do?

## Next to the PHP of Remi and of the system

`tests/packages/beside-remi.sh` installs the three in one clean container: the
packages of Remi with the extensions servers use today, the PHP of AlmaLinux,
and ours.

- No file is in two packages, and `rpm -V` finds no file of the others changed.
- The version, the `php.ini`, the directory of modules and the list of modules
  of the other two are the same before ours, with ours, and after ours is gone.
- Ours does not look at any path of theirs, and Remi at none of ours.
- `sodium` uses our library even with another `libsodium` in the system.
- **The change of a server:** with both installed, the one of Remi is removed.
  Ours stays the same, and each extension is used again.

### What ours does not have

The extensions, functions, classes, constants, settings, algorithms, stream
wrappers, image formats and database drivers of both are listed and compared.
The test stops if ours lacks anything that is not in
`tests/packages/remi-accepted.txt`:

| What | Why |
| --- | --- |
| `chroot()`, on the command line | PHP leaves it out when it is built the way ours is, and only root can use it |
| `intltz_get_iana_id()`, on AlmaLinux 9 | It needs a newer ICU than the one of the system |

The packages of Remi come from the network, at the version they have on the
day. It is tried three times; if they cannot be brought, the test fails,
because what was not compared is not equal.

## Inside a site

`tests/packages/blocked.sh` runs the FPM the way a hosting panel does: as the
user of the site, without root, `ondemand`, with a socket that only the web
server may open. The pool blocks the functions in
`tests/packages/blocked-functions.txt`:

`exec`, `passthru`, `shell_exec`, `system`, `proc_open`, `popen`, `pcntl_exec`
and `show_source`.

A page then tries to use them, and to get them back:

- each one does not exist, and neither do the backticks;
- neither `ini_set()` nor a `.user.ini` changes `disable_functions`,
  `enable_dl`, `open_basedir` or `sendmail_path`. The test checks that the
  `.user.ini` was read, so it was refused and not missed;
- `dl()` loads nothing;
- there is no `ffi`, no `pcntl` and no function of theirs;
- `mongodb` does not load a library the page points to, and `memcached` has no
  SASL ([extensions.md](extensions.md));
- `imagick` neither reads a text from a file nor runs a script, even with
  another policy in the site ([libraries.md](libraries.md#imagemagick));
- a file outside the home is not read.

All extensions are installed during the test. The FPM starts without the list,
and a page runs `exec()`: this is how we know that the test sees a function that
does run, and that the block comes from the pool. Then the list is written, the
FPM gets a `SIGUSR2`, and the same page, which `opcache` had in memory, stops.
On the command line the functions work, as Composer needs.

**One FPM, one list.** All pools of a master share the memory of `opcache`. A
page compiled in a pool that has a function is used as it is in a pool that
blocks it, and there PHP calls another function in its place: we saw
`escapeshellarg()` instead of `exec()`. This is how PHP works, and not
something of these packages. Pools with different lists need masters of their
own, and a change of the list needs a reload.

**Blocking functions is not isolation.** It takes the easy ways from somebody
who broke into a site. What keeps one site from another is the user it runs as.
