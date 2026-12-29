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

These are optional, and **do not come with PHP**. Each one has its own author,
its own version and its own fixes:

| Package | What it is | Not in |
| --- | --- | --- |
| `xr-php84-apcu` | Keeps data in memory between the requests of one FPM | |
| `xr-php84-igbinary` | A smaller and faster way to write PHP data | 8.5, 8.6 |
| `xr-php84-msgpack` | Writes data in the MessagePack format | 8.6 |
| `xr-php84-redis` | Talks to Redis and Valkey. Packs with LZF, LZ4 and Zstandard, and writes with `igbinary` and `msgpack`, that come along in the PHP lines that have them | |

The memory of `apcu` belongs to the FPM, and every pool of that FPM sees it: one
FPM for sites of two owners would show the data of one to the other.

## What is inside

Two files for each module, and nothing else but the license of the ones that do
not come with PHP:

```
/opt/xrpanel/php/84/lib/modules/gd.so
/opt/xrpanel/php/84/etc/php.d/20-gd.ini
```

PHP reads the `.ini` files in the order of their names. The number in front is
the `priority` of the recipe: a module that uses another one comes after it.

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

`redis` talks to a real server, the one AlmaLinux has: every way to write data
with every way to pack it, and the sessions of PHP. The others that do not come
with PHP also run, when they are compiled, the tests their authors wrote.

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
stable version for it. We do not build them from development code. On 29 December
2026:

| Extension | Newest stable version | 8.5 | 8.6 |
| --- | --- | --- | --- |
| `igbinary` | 3.2.16 | does not compile | does not compile |
| `imagick` | 3.8.1 | | does not compile |
| `ioncube` | | | there is no loader for it |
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
