# The extensions

One package for each recipe in `recipes/extensions/`. An extension is on when
its package is installed, and off when it is removed: there is nothing else to
turn.

| Package | Modules |
| --- | --- |
| `xr-php84-bcmath` | `bcmath` |
| `xr-php84-gd` | `gd`, with PNG, JPEG, WebP, AVIF, GIF, XPM and FreeType. Brings `xr-lib-libavif` |
| `xr-php84-intl` | `intl` |
| `xr-php84-mbstring` | `mbstring` |
| `xr-php84-mysqlnd` | `mysqlnd`, `mysqli`, `pdo_mysql`. Needs `xr-php84-pdo` |
| `xr-php84-opcache` | `opcache`, with the compiler to machine code (JIT), which PHP leaves off. Up to PHP 8.4: from 8.5 on it is part of PHP |
| `xr-php84-pdo` | `pdo`, `sqlite3`, `pdo_sqlite` |
| `xr-php84-soap` | `soap` |
| `xr-php84-sodium` | `sodium`. Brings `xr-lib-libsodium` |
| `xr-php84-xml` | `dom`, `simplexml`, `xml`, `xmlreader`, `xmlwriter`, `xsl` |
| `xr-php84-zip` | `zip` |

`curl` has no package: it is in the base, `xr-php84`. With it, these are the
first twelve, that are installed unless someone says otherwise.

These come with PHP too, and are optional:

| Package | What it is |
| --- | --- |
| `xr-php84-gmp` | Whole numbers of any size |
| `xr-php84-ldap` | Talks to a directory of users, such as OpenLDAP and Active Directory. Without SASL: see below |
| `xr-php84-pgsql` | PostgreSQL: `pgsql` and `pdo_pgsql`. Needs `xr-php84-pdo` |
| `xr-php84-tidy` | Checks and repairs HTML. Brings `xr-lib-tidy-html5`: read [what to expect of it](libraries.md#tidy-html5) |

These are optional, and **do not come with PHP**. Each one has its own author,
its own version and its own fixes:

| Package | What it is | Not in |
| --- | --- | --- |
| `xr-php84-apcu` | Keeps data in memory between the requests of one FPM | |
| `xr-php84-igbinary` | A smaller and faster way to write PHP data | 8.5, 8.6 |
| `xr-php84-imagick` | Changes images, with ImageMagick. Brings `xr-lib-imagemagick`, and **only accepts what sites use**: read [its policy](libraries.md#imagemagick) | 8.6 |
| `xr-php84-ioncube` | Runs the PHP files that were encoded with ionCube. **Its author gives it ready, without the code**: read [below](#ioncube) | 8.6 |
| `xr-php84-memcached` | Talks to memcached. Packs with FastLZ, zlib and Zstandard, writes with `igbinary` and `msgpack` as `redis` does, and brings `xr-lib-libmemcached` | 8.6 |
| `xr-php84-mongodb` | Talks to MongoDB. Packs with Snappy, zlib and Zstandard | |
| `xr-php84-msgpack` | Writes data in the MessagePack format | 8.6 |
| `xr-php84-redis` | Talks to Redis and Valkey. Packs with LZF, LZ4 and Zstandard, and writes with `igbinary` and `msgpack`, that come along in the PHP lines that have them | |
| `xr-php84-xdebug` | **Not for a server with sites.** Shows what a program does, step by step | 8.6 |

`make list` marks with `!` what is not for production, and the recipe says it in
`for_production`. `xdebug` makes every page slower, turns off the compiler of
`opcache` while it watches, and shows the inside of a program to whoever opens
its pages. It starts in the mode its author chose, `develop`; `xdebug.mode`
changes it.

The memory of `apcu` belongs to the FPM, and every pool of that FPM sees it: one
FPM for sites of two owners would show the data of one to the other.

### ionCube

Some who sell programs in PHP encode them with ionCube, and those files only run
with its loader. ionCube Ltd. gives the loader without charge, and does not give
its code. So this one is not like the others:

- **we do not compile it, and nobody here read what is inside.** What we know is
  that it is the file its author published: the digest in the recipe is of the
  file at ionCube's own address, for that version;
- not one byte of it changes. The package has the loader, its license and the
  line that turns it on;
- it is never there by default, and the recipe cannot say otherwise. Who does
  not need it should not have it;
- it is the first thing PHP loads, before `opcache`: it refuses to start after
  another Zend extension. The numbers below 10 in the names of the `.ini` files
  are for that;
- **the compiler to machine code of `opcache` (JIT) does not work with it.** PHP
  leaves the compiler off, so nothing changes until somebody turns it on. With
  the loader there, PHP writes a warning and keeps it off. The rest of `opcache`
  works;
- a new one comes out a few times a year, and only then the digest changes: the
  address in the recipe has the version.

[Its license](https://www.ioncube.com/legal/loaders/eula), read on 31 December
2026, lets anyone give the loader to others, alone or with something else, and
in something that is sold. In return:

| It asks for | What we do |
| --- | --- |
| The license goes along | `LICENSE.txt`, as it came, is in the package |
| No other brand on it | It is called ionCube in the package, in the description and in the panel |
| Nobody changes it, nor takes it apart to see how it works | It is copied, and the build compares the two. Our tests only use it |

"ionCube" is a trademark of ionCube Ltd., that has nothing to do with this
project.

No other extension may come like this: the list of the ones that may is in
`crates/xr-php/src/prebuilt.rs`, with the address of each one.

### What we leave out of them

Sites run with functions such as `exec` blocked, and some parts of these
extensions load a library from a place the site chooses. Their authors turn them
on. We turn them off, and the test of the blocked functions tries them:

| Extension | Without | Because | What does not work |
| --- | --- | --- | --- |
| `mongodb` | The encryption made by the client | An option of the connection says which library to load, or which program to start | Fields that are encrypted before they leave PHP. TLS works, and so does the encryption of the server |
| `mongodb` | SASL | It loads what is in the directory of the variable `SASL_PATH`, that a site can set | Kerberos. The ordinary user and password work |
| `memcached` | SASL | The same | A memcached that asks for a password. The ones of a server are reached by a socket or by its own address |

| `ldap` | The functions of SASL | They would use it on purpose | Kerberos. The ordinary user and password work, and so does TLS |

**With `ldap` this is only a part of the answer.** The library of the system,
`libldap`, starts SASL by itself in any connection, and we do not compile it. A
page that may call `putenv()` can set `SASL_PATH` before it connects, and the
libraries of that directory are loaded into PHP. The same page does not need
`ldap` for that: `curl`, that is in every PHP, loads one with `OPENSSL_ENGINES`
where OpenSSL still has engines. What closes both is to have **`putenv` in the
list of blocked functions** of the sites.

TLS in `mongodb` follows the policy of the system, as the rest of PHP does.

`mongodb` brings the libraries of MongoDB inside, so a fix of theirs is a new
version of the extension.

## What is inside

Two files for each module, and nothing else but the license of the ones that do
not come with PHP:

```
/opt/xrpanel/php/84/lib/modules/gd.so
/opt/xrpanel/php/84/etc/php.d/20-gd.ini
```

PHP reads the `.ini` files in the order of their names. The number in front is
the `priority` of the recipe: a module that uses another one comes after it, and
`05-ioncube.ini` is before all.

An `.ini` someone changed is never overwritten, like `php.ini`: an update leaves
the new one next to it as `.rpmnew`, and a removal keeps the changed one as
`.rpmsave`. PHP reads neither.

## Which PHP they go with

Each extension that comes with PHP requires **the very build of PHP it was compiled with**, version
and release. The package manager refuses:

- the extension without PHP, or with any other build of it;
- an update of PHP that would leave an installed extension behind.

So an update is always of everything of that PHP that is installed, at once.

The ones that do not come with PHP require **its API**, `xr-php84(api)`, that is
the same in the whole 8.4 line. A fix of `redis` goes out without PHP, and a fix
of PHP without `redis`. The package manager refuses them in another PHP line.

In PHP 8.6 the regular expressions of `mbstring` (`mb_ereg` and the like) work,
and PHP says they are deprecated: their library is no longer maintained.

The libraries of the system come in by themselves: `rpmbuild` reads each module
and writes down what it needs. All of them come from the repositories AlmaLinux
has on from the start; neither EPEL nor CRB is needed. What those repositories
do not have, we compile: [libraries.md](libraries.md).

## How they are tested

On the ordinary system, in a clean container, one extension at a time:

- the package has no script, and only the files of its modules;
- the command line and the FPM show its modules, and no other;
- **it is used**: `gd` writes and reads images, `intl` writes a number as Brazil
  does, `soap` asks and answers. Each one has a test in
  `tests/packages/extensions/`, and a recipe without a test fails `make test`;
- removing it turns it off, and leaves neither a file nor a package behind.

Then all of them together, and each one is used again.

`redis` and `memcached` talk to a real server, the one AlmaLinux has: every way
to write data with every way to pack it, and the sessions of PHP. So does
`pgsql`, with a password, and with each type of data. AlmaLinux does not have
MongoDB nor an LDAP server to install, so `mongodb` and `ldap` talk to a small
one, written in the test: it shows that the two sides understand each other,
that each way to pack is used, and that `ldap` does not trust a certificate
nobody told it to, but no data is kept. `xdebug` measures a program and calls an editor.

`imagick` makes and reads the formats it accepts, and then tries to get past its
policy: files of nine other formats, under their own name and called `.jpg`,
programs left where it would find them, addresses, images that say they are
enormous, and a policy of the site.

`ioncube` is tested **without an encoded file**: the encoder is not free. The
tests show that it loads first and without a word, that the other extensions and
ordinary pages work with it, and that its two functions for files,
`ioncube_read_file()` and `ioncube_write_file()`, stop at `open_basedir`. They do
not show an encoded program running, nor that one finds `exec` blocked as the
other pages do. Whoever has such a program should try both before trusting it.

With `ioncube` there is no JIT, so after all the extensions are tested together
it is removed, and the others are tested together once more.

`apcu`, `igbinary` and `msgpack` also run, when they are compiled, the tests
their authors wrote.

In the build image, a PHP of another version and one of the same version packed
again are offered to an extension that comes with PHP, and the package manager
refuses both. For the others, it accepts another version of the same line, and
refuses a PHP with another API.

What the tests expect comes from the recipes:

```bash
cargo run --locked -- contents 8.4
```

## What a new PHP does not have yet

A new PHP line starts without the extensions whose authors have not published a
stable version for it. We do not build them from development code. On 31 December
2026:

| Extension | Newest stable version | 8.5 | 8.6 |
| --- | --- | --- | --- |
| `igbinary` | 3.2.16 | does not compile | does not compile |
| `imagick` | 3.8.1 | | does not compile |
| `ioncube` | 15.5.1 | | there is no loader for it |
| `memcached` | 3.4.0 | | does not compile |
| `msgpack` | 3.0.1 | | does not compile |
| `xdebug` | 3.5.3 | | refuses it; 3.6 is an alpha |

We tried each one, but `ioncube`, against our own PHP. Changing the one line that
stops `igbinary` makes it compile, and then some of its own tests fail, more in
8.6 than in 8.5: it waits for its author.

They are in `waiting`, in the recipe of the PHP line, and `make list` shows them.
None is one of the first twelve, which every line has.

## Adding one

1. Write the recipe ([recipes.md](recipes.md)). For what comes with PHP, the
   option of `configure` ends in `=shared`. For what does not, `[outside]` says
   where it comes from. Find its digest in two places that do not depend on each
   other.
2. Write `tests/packages/extensions/<name>.php`, that uses it.
3. A PHP line that cannot have it goes in `waiting` of that line.
4. `make test`, and the CI does the rest.

One whose author does not give the code does not enter. `ioncube` is the
exception, [and why](#ioncube) is above.
