# The gate

Before the recipes exist, a few questions have to be answered by measuring.
Their answers decide how the packages are built. The scripts in `gate/` are
**throwaway**: they leave the repository when the answers are in.

**State:** all seven questions are measured. One answer changed how the
packages for AlmaLinux 10 are compiled (question 5); the run after that change
is the one that confirms it.

## What is built

PHP 8.4 with the twelve extensions of the first list (`opcache`, `mysqlnd`,
`pdo`, `gd`, `intl`, `mbstring`, `xml`, `zip`, `curl`, `bcmath`, `soap` and
`sodium`), on AlmaLinux 9 and 10, `x86_64`. The tree is compiled once and
packed twice, so the two packers get exactly the same files.

Every download is pinned by its SHA-256, in `gate/env.sh`.

## The questions

| # | Question | How it is measured |
| --- | --- | --- |
| 1 | How long does one PHP version take, and how big is it? | Time of each phase and size of each package, on the CI runner |
| 2 | `rpmbuild` or nFPM? | Both pack the same tree; the report compares size, dependencies, files, modes and flags, and installs both in clean containers |
| 3 | Which libraries does the base system not have? | `dnf repoquery` in BaseOS, AppStream and CRB. CRB is for building only: a server does not have it on |
| 4 | Which SELinux labels do our paths get? | The policy files of each release. The FPM in enforcing mode is **not** measured |
| 5 | Which is the oldest processor that works? | The packages are compiled for `x86-64-v2` and run on an emulated processor of that level, on the v2 variant of AlmaLinux 10 |
| 6 | Does `SIGUSR2` work after the package is replaced under a running FPM? | Eight clients ask for pages without a pause during an upgrade and six reloads. Every answer has to be 200, including a request that was already running |
| 7 | What does our PHP lack, next to the one in use today? | Both are installed in one container, and their extensions, functions, classes, constants and settings are compared |

## How to run it

On GitHub, the `gate` workflow runs when something in `gate/` changes. The
reports and the logs of the last run are in the branch `gate-reports`.

On a Linux machine with Docker:

```bash
gate/run.sh 9
gate/run.sh 10
```

The report is written to `out/el9/gate-el9.md` and `out/el10/gate-el10.md`.
Nothing is installed on the machine: every stage runs in its own container.

## Results

Measured on 21 December 2026 with PHP 8.4.29, on AlmaLinux 9.9 and 10.3, on a
GitHub runner with 4 processors. The complete reports are in the branch
`gate-reports`.

### 1. Time and size

| | AlmaLinux 9 | AlmaLinux 10 |
| --- | --- | --- |
| Compiling PHP | 4 to 5 min | about 4 min |
| The whole build, with dependencies and packing | 5 to 8 min | 6 to 11 min |
| Installed, without debug information | 54.7 MiB | 54.5 MiB |
| Base package | 5.5 MiB | 5.6 MiB |

The spread between runs comes from the runner and from downloads.

### 2. rpmbuild and nFPM

- The dependencies are the same, but only because the script ran the scanner
  of `rpm` and gave its answer to nFPM. By itself nFPM finds none.
- Files, owners and flags are the same. nFPM records symbolic links with
  empty permissions.
- The packages of nFPM are up to 50% bigger.
- Removing the packages of nFPM leaves the directories behind, because they
  have to be declared one by one.

### 3. Libraries the base system does not have

| Library | Needed by | AlmaLinux 9 | AlmaLinux 10 |
| --- | --- | --- | --- |
| libsodium | `sodium` | missing | missing |
| libavif | AVIF images in `gd` | missing | missing |
| libmemcached | `memcached` | only in CRB | missing |
| libtidy | `tidy` | missing | missing |
| ImageMagick | `imagick` | missing | missing |

`oniguruma` and `libzip` are in the base system; only their headers are in
CRB, which is on in the build container and never on a server.

### 4. SELinux labels

Our programs get `bin_t`, the modules `lib_t` and the configuration `etc_t`,
on both releases. The PHP in use today gets the same `bin_t`. The FPM in
enforcing mode was not measured.

### 5. Oldest processor

- **AlmaLinux 9:** the packages run on an emulated `x86-64-v2` processor, with
  the JIT on and off.
- **AlmaLinux 10:** packages compiled on the ordinary system do **not**. The
  loader stops with `CPU ISA level is lower than required`. The compiler flags
  were right, but the start-up code that this system links into every program
  carries a mark that asks for `x86-64-v3`.

### 6. SIGUSR2 after the package is replaced

| | AlmaLinux 9 | AlmaLinux 10 |
| --- | --- | --- |
| Requests during the upgrade and six reloads | 6576 | 6663 |
| Answers other than 200 | 0 | 0 |
| Request of 3 s that was running during the reload | 200 | 200 |
| The master runs the new file after the signal | yes | yes |

### 7. Next to the PHP in use today

No extension, class, constant or setting is missing, and installing ours
changed no file of theirs. What is missing:

| What | Why |
| --- | --- |
| AVIF images in `gd` | Needs libavif and an AV1 codec, which the base system does not have |
| `intltz_get_iana_id()`, on AlmaLinux 9 only | Needs a newer ICU than the one of the system |
| `chroot()`, on the command line | PHP leaves it out when it is built the way ours is |

The first run also missed `mhash` and the argon2 of OpenSSL; both are options
of the build and are on now. The second makes the packages need OpenSSL 3.2:
AlmaLinux 9.5 or newer.

A plain build of PHP also gives `pcntl` to the FPM. The gate links the FPM with
the list of extensions PHP generates without it, and checks that it is gone.

## Decisions

| # | Decision |
| --- | --- |
| 1 | Each version and system is a job of its own, side by side |
| 2 | **rpmbuild**, with the spec generated from the recipe |
| 3 | We build libsodium, libmemcached, libtidy and ImageMagick, and follow their security fixes |
| 4 | Nothing to add to the packages |
| 5 | The packages for AlmaLinux 10 are compiled **on its `x86-64-v2` variant**, and installed on both |
| 6 | The upgrade is: replace the package, then send `SIGUSR2` |
| 7 | The base package holds what the comparison showed. `chroot()` and `intltz_get_iana_id()` stay out. AVIF is still open |
