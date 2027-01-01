# Building

A build has two halves. The first one uses the network and touches nothing: it
brings the source and checks it. The second one compiles, in a container
**without network**, with what the first half left.

## The source

```bash
make source PHP=8.4
```

It leaves in `out/sources/8.4/` the source of PHP. With it come the
extensions of that PHP line that do not come with PHP, checked by the digest in
their recipes. Our libraries are the same for
every PHP, and `make libraries` brings theirs to `out/sources/libraries/`, with
the same command without a number. Nothing gets its final name before it passes everything, and
what is refused is removed.

| Check | On what | What it proves |
| --- | --- | --- |
| SHA-256 | Every file | It is the file the recipe was written for |
| OpenPGP signature | The source of PHP | It was released by the PHP project |

The keys come from php.net, like the file, so having them proves nothing.
What proves is the **fingerprint** in the recipe: someone who changed the file,
the signature and the keys at php.net would still not have a key with that
fingerprint. The name on a key is ignored, since anyone can make a key with any
name.

A signature is refused when it is of another file, when its key expired or was
revoked, when a second signature next to it is not good, and when there is none
— even if the SHA-256 is right.

The keys of whoever runs the command are never used: `gpg` works in a directory
made for this and removed after.

To check the files of a directory instead of downloading them:

```bash
cargo run --locked -- source 8.4 --into out/sources/8.4 --from /some/directory
```

### When a new PHP version comes out

1. Change `version`, `source` and `sha256` in `recipes/versions/<line>.toml`,
   and put `release` back to 1. The digest is in the announcement at php.net.
2. If a new release manager signed it, the command stops and says the
   fingerprint. Compare it with <https://www.php.net/gpg-keys.php> before
   adding it to `signed_by`. Never copy it from the message alone.

## The build image

```bash
make image SYSTEM=almalinux-10
```

It needs Docker on `x86_64`. The image is the official one of the system,
pinned by its digest, with every package the recipes ask for in `tools` and
`build`. The file that makes it is written from the recipes:

```bash
cargo run --locked -- containerfile almalinux-10
```

Two things are checked in the image, already without network:

- every package the recipes ask for is there;
- a program compiled in it does not ask for a processor newer than the one in
  the recipe. AlmaLinux 10 is compiled on its `x86-64-v2` variant because of
  this ([gate.md](gate.md), question 5).

The base is pinned, and the packages on top are the newest ones on the day of
the build. The list of what was installed is in `out/images/<system>.packages`.

## The packages

```bash
make source PHP=8.4
make image SYSTEM=almalinux-10
make libraries SYSTEM=almalinux-10
make packages PHP=8.4 SYSTEM=almalinux-10
make test-packages PHP=8.4 SYSTEM=almalinux-10
```

`make libraries` is done once for each system. `make packages` does it by itself
when they are not there, and then as many PHPs as wanted use the same ones. Both
check the source again, write the file `rpmbuild` reads, and compile in the
build image without network (`scripts/compile.sh`). Those files come from the
recipes and can be read before:

```bash
cargo run --locked -- spec 8.4 almalinux-10
cargo run --locked -- library-spec libsodium almalinux-10
```

With more than one PHP made, this tests them in one system:

```bash
make test-together SYSTEM=almalinux-10
```

The build stops by itself when:

- `configure` does not know an option of the recipes, which PHP only warns
  about;
- the API number of the source is not the one in the recipe;
- PHP shows a module that is not in the recipe, or lacks one that is;
- the FPM has `pcntl`;
- the extensions, turned on by the files of their packages, are not exactly the
  ones of the recipes, on the command line or in the FPM;
- a library does not have the name inside that the recipe says, or `libsodium`
  fails one of its own tests;
- a module that uses no library of ours looks in our directory, or one that
  does use it does not;
- a file was installed that no package takes.

What goes in the packages, and how they are tested, is in
[packages.md](packages.md).

## In the CI

The `build` workflow does all of the above, for what changed. See
[ci.md](ci.md).
