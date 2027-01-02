# xrpanel-php

PHP packages for Enterprise Linux: several PHP versions side by side, built
from the official PHP sources.

> **Experimental.** Nothing here is ready for a server yet. What is published is
> in the channel `testing`, for trying, and names, paths and formats may still
> change.

## What this will be

- One package per PHP version (`xr-php84`) and one per extension
  (`xr-php84-gd`), installed under `/opt/xrpanel/php/84/`.
- Nothing is written to `/usr/bin/php`: the packages live next to the PHP of
  the system and next to other repositories.
- The sources are the ones published by php.net, checked before every build.
- Signed packages and a signed index of what exists.

First targets: PHP 8.3, 8.4, 8.5 and 8.6 on AlmaLinux 9 and 10, `x86_64`.

## Where it stands

| | |
| --- | --- |
| [docs/gate.md](docs/gate.md) | What was measured before starting, and the decisions |
| [docs/recipes.md](docs/recipes.md) | The recipes, their rules and what is never built |
| [docs/build.md](docs/build.md) | The image that compiles, and how the source is checked |
| [docs/ci.md](docs/ci.md) | What the CI does, and who may do what |
| [docs/packages.md](docs/packages.md) | What is inside the packages, and what they promise |
| [docs/extensions.md](docs/extensions.md) | The packages of the extensions |
| [docs/libraries.md](docs/libraries.md) | The libraries the system does not have, and who follows their fixes |
| [docs/index-format.md](docs/index-format.md) | The index: which packages there are, and how to know if a file is the right one |
| [docs/signing.md](docs/signing.md) | The keys, what each one signs, and what to do when one is lost |
| [docs/channels.md](docs/channels.md) | Where the packages are, and how something gets there |
| [docs/compatibility.md](docs/compatibility.md) | Next to the PHP of Remi and of the system, and what a site may not do |

PHP 8.3, 8.4, 8.5 and 8.6 with their extensions are built in the CI, and tested
alone and side by side. Nothing is published yet.

## Tests

```bash
make test
```

It runs on Linux and macOS, and needs `git`, `bash` and Rust; the version is in
`rust-toolchain.toml`.

## License

The recipes and scripts in this repository are under the
[Apache License 2.0](LICENSE). PHP, each extension and each library keep
their own licenses.
