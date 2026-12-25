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
first twelve.

## What is inside

Two files for each module, and nothing else:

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

Each extension requires **the very build of PHP it was compiled with**, version
and release. The package manager refuses:

- the extension without PHP, or with any other build of it;
- an update of PHP that would leave an installed extension behind.

So an update is always of everything that is installed of that PHP, at once.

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

In the build image, a PHP of another version and one of the same version packed
again are offered to an extension, and the package manager refuses both.

What the tests expect comes from the recipes:

```bash
cargo run --locked -- contents 8.4
```

## What a new PHP does not have yet

A new PHP line starts without the extensions whose authors have not published a
stable version for it. We do not build them from development code. For PHP 8.6,
on 25 December 2026:

| Extension | Newest stable version | For 8.6 |
| --- | --- | --- |
| `igbinary` | 3.2.16 | does not compile |
| `imagick` | 3.8.1 | does not compile |
| `ioncube` | | there is no loader for it |
| `memcached` | 3.4.0 | does not compile |
| `msgpack` | 3.0.1 | does not compile |
| `xdebug` | 3.5.3 | refuses it; 3.6 is an alpha |

We tried each one, but `ioncube`, against our own 8.6.1. `apcu` 5.2.0 and `redis`
6.4.0, published that same week, compile and load.

They are in `waiting`, in `recipes/versions/8.6.toml`, and `make list` shows
them. None is one of the first twelve, which 8.6 has.

## Adding one

1. Write the recipe ([recipes.md](recipes.md)). For what comes with PHP, the
   option of `configure` ends in `=shared`.
2. Write `tests/packages/extensions/<name>.php`, that uses it.
3. A PHP line that cannot have it goes in `waiting` of that line.
4. `make test`, and the CI does the rest.
