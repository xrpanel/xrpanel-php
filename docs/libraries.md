# The libraries of ours

AlmaLinux does not have a few libraries the extensions need. We compile them,
and **their security fixes become our work**: when one comes out, we publish.
That is why the list is short, and why a library enters only when nothing in
the system does the same.

| Library | Version | For | Needs | Fixes are announced in |
| --- | --- | --- | --- | --- |
| `libsodium` | 1.0.22 | `sodium` | | <https://github.com/jedisct1/libsodium/releases> |
| `libavif` | 1.4.2 | AVIF images in `gd` | `libaom` | <https://github.com/AOMediaCodec/libavif/releases> |
| `libaom` | 3.15.3 | The codec inside those images | | <https://aomedia.googlesource.com/aom/+/refs/heads/main/CHANGELOG> |
| `libmemcached` | 1.2.0 | `memcached` | | <https://github.com/awesomized/libmemcached/releases> |
| `imagemagick` | 7.1.2-39 | `imagick` | | <https://github.com/ImageMagick/ImageMagick/security/advisories> |
| `tidy-html5` | 5.8.0 | `tidy` | | <https://github.com/htacg/tidy-html5/releases> |

libavif can use several codecs. `libaom` is the only one that both reads and
writes, so it is one library to follow instead of two. It is also the one that
needs the most attention: sites give it images sent by anybody.

`libmemcached` is the one its new maintainers publish: the first author stopped
in 2014. It has four libraries inside, always of the same version, and goes
without SASL ([extensions.md](extensions.md)).

The recipe of each one is the source of this table ([recipes.md](recipes.md)).

### ImageMagick

It reads images sent by anybody, and **it is the one with the most security
fixes**: there is a new version every few weeks, and most have one. So ours is
as small as we could make it, and has a policy that a site cannot change.

| It accepts | |
| --- | --- |
| Formats | JPEG, PNG, GIF and WebP. ICO is only written |
| What is not a file | A colour, a gradient, a pattern and a text |
| Width and height | Up to 16,000 pixels each |
| Memory of each process | 256 MiB, then 512 MiB of files in memory, then 1 GiB of disk. Past that it stops |
| Images in an animation | Up to 512 |
| Time with one image | 120 seconds |

Everything else is refused, whatever the name of the file says:

- **No other format**: SVG, PDF, PostScript, video, TIFF, BMP, HEIC and AVIF
  among them. For AVIF there is `gd`. A PDF would need Ghostscript, that is
  another program.
- **No program**: it never starts one.
- **No address**: the library has no way to open one. `imagick` itself, given
  the address of an image, asks PHP to open it, as `file_get_contents()` does,
  and `allow_url_fopen` decides.
- **No text from a file**: `caption:@/some/file` does not read it.

The policy is in `recipes/libraries/imagemagick.toml`, and goes **inside the
library**. The usual `policy.xml` does not exist, and neither a file of the site
nor a variable such as `MAGICK_CONFIGURE_PATH` brings another one.

What whoever has a server should know:

- This memory is not counted in the `memory_limit` of PHP. In our tests, making
  an image of 24 megapixels smaller took 280 MB, and one of 48 took 430. Give
  the FPM of a site a limit of its own.
- A text needs the path of a font: there is no default one.
- It works with 16 bits for each colour and without HDRI, that would take twice
  the memory. So does the package of Debian.

### tidy-html5

**Nobody has published a stable version since July 2021**, and three defects
announced in 2025 have no fix of its authors: CVE-2025-6496, CVE-2025-6497 and
CVE-2025-6498. The first stops the program, the second stops only a build for
testing, that ours is not, and the third wastes memory. Debian delivers
this same version, and calls them minor.

We also saw it stop, or take more than 20 seconds, with a page of 100,000 marks
one inside the other; with 20,000 it works. In a site, that ends one process of
its FPM, and the FPM starts another. So `tidy` is optional, and it is for pages
the site trusts, or of a limited size.

## Where they are

```
/opt/xrpanel/php/lib/libsodium.so.26
```

One copy, for all PHP versions, compiled once for each system. The directory is not one of the system, and the
system is not told about it: no other program finds these libraries, and a
library of the same name in the system does not get in the way. The modules
that use one carry the path inside (`RUNPATH`), and nothing else does.

| Package | What is inside |
| --- | --- |
| `xr-lib-libsodium` | The library. It comes along with `xr-php84-sodium` |
| `xr-lib-libsodium-devel` | The headers, to compile PHP. A server does not need it |

## A fix in a library does not need a new PHP

An extension asks for two things: the name the library has inside, with its
number, and a version not older than the one it was compiled with.

```
xr-lib-libsodium(libsodium.so.26) >= 1.0.22
```

So a fix is a new package of that library only, and it goes in under all PHP
versions at once. **A PHP that is running keeps the old one in memory until it
is reloaded.**

The number changes when what was compiled before no longer works. The recipe
says it in `sonames`, and the build stops when the library says another. Then
the extensions have to be compiled again too, and the package manager refuses
to mix the two.

## When a fix comes out

1. Change `version`, `source` and `sha256` in `recipes/libraries/<name>.toml`,
   and put `release` back to 1.
2. Compare the digest with another source that publishes it. The build does
   not check a signature for any of them yet, only this digest: it is the recipe that says
   which file is the good one.
3. Read what changed in how it is compiled. A new option is on unless the
   recipe says otherwise: libaom 3.15 has one, `ENABLE_APPS`, for two programs
   that are not delivered.
4. `make test`, and the CI builds and tests every PHP that uses it.

## How they are tested

- `libsodium` runs its own tests, compiled as it is delivered.
- Each package has no script, puts nothing outside its directory, offers
  nothing to the system and carries its license.
- After installing, the system does not know them (`ldconfig -p`).
- An extension without its library is refused by the package manager.
- `sodium`, `gd`, `imagick`, `memcached` and `tidy` are used, and the test looks in the memory of
  PHP to see that the library is the one in our directory.
