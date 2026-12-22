# xrpanel-php

PHP packages for Enterprise Linux: several PHP versions side by side, built
from the official PHP sources.

> **Experimental.** Nothing here is ready for a server yet. There are no
> published packages, and names, paths and formats may still change.

## What this will be

- One package per PHP version (`xr-php84`) and one per extension
  (`xr-php84-gd`), installed under `/opt/xrpanel/php/84/`.
- Nothing is written to `/usr/bin/php`: the packages live next to the PHP of
  the system and next to other repositories.
- The sources are the ones published by php.net, checked before every build.
- Signed packages and a signed index of what exists.

First targets: PHP 8.3, 8.4, 8.5 and 8.6 on AlmaLinux 9 and 10, `x86_64`.

## Where it stands

The project is at its **gate**: a set of measurements that decides how the
packages will be built. See [docs/gate.md](docs/gate.md).

## Tests

```bash
make test
```

It needs only `git` and `bash`, on Linux or macOS.

## License

The recipes and scripts in this repository are under the
[Apache License 2.0](LICENSE). PHP, each extension and each library keep
their own licenses.
