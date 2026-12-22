# The gate

Before the recipes exist, a few questions have to be answered by measuring.
Their answers decide how the packages are built. The scripts in `gate/` are
**throwaway**: they leave the repository when the answers are in.

**State:** the scripts are ready, the results are not in yet.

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
report is on the summary page of the run, and the logs are in its artifacts.

On a Linux machine with Docker:

```bash
gate/run.sh 9
gate/run.sh 10
```

The report is written to `out/el9/gate-el9.md` and `out/el10/gate-el10.md`.
Nothing is installed on the machine: every stage runs in its own container.

## Results

To be written from the first complete run.

## Decisions

To be written with the results.
