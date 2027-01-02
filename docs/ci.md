# The CI

| Workflow | When | What it does |
| --- | --- | --- |
| `test` | Every push and pull request | `make test`: everything that does not build PHP |
| `build` | Every push to `main` and `feat/**`, and every pull request | Compiles and tests the packages that changed |
| `keys` | By hand, on `main` | Shows that the keys in the secrets are the right ones ([signing.md](signing.md)) |

A pull request needs two green checks to enter `main`: **test** and **build**.

## What is built

Only what changed. `scripts/plan.sh` compares with what was there before:

| Where | Compared with |
| --- | --- |
| A pull request | The branch it goes into |
| A push to `feat/**` | The point where the branch left `main` |
| A push to `main` | What was there when `testing` was last published ([channels.md](channels.md)) |
| Started by hand | Nothing: everything is built |

- **Only recipes changed:** `xr-php plan` says which PHP lines and systems get
  different packages because of it. A new digest of PHP 8.4 builds PHP 8.4, on
  every system. A fix in `libaom` builds every PHP that uses it. A new image of AlmaLinux 9 builds every PHP, on AlmaLinux 9.
- **Only documents changed**, or comments: nothing is built, and the check is
  green in seconds.
- **Anything else changed**, such as the tool, a script or a test of the
  packages: everything is built. When in doubt it builds too much, and never
  too little.

```bash
bash scripts/plan.sh main   # what your branch would build
```

## What each build does

1. **Our libraries**, once for each system: they are the same for every PHP.
2. **Each PHP on each system**, at the same time, with those libraries:
   brings the source, checks the digest and the signature, makes the build image
   and checks it, compiles without network, and installs and tests the packages
   in clean containers.
   The last of these tests are the ones of PHP itself.
3. **The PHPs side by side**, on each system where two or more were built. When
   it is all of them, a rehearsal of what is published too: the packages and the
   index are signed, with keys made there, and checked as who downloads them has
   to ([signing.md](signing.md)).

On `main`, and only there, what passed is then signed, published in `testing` and
installed from there: [channels.md](channels.md).

Before anything is built, `scripts/check-numbers.sh` refuses a package that
changed and did not get a new number.

The check named `build` is the sum of all this, but the publication. It exists even when there is
nothing to build, so the protection of `main` always has its answer.

## The tests of PHP itself

The source of PHP brings its own tests, more than twenty thousand files. They
run against our packages, already installed in the system the servers have
(`tests/packages/php-tests.sh`): as an ordinary user, with the `php.ini` and the
extensions we deliver, and with `opcache` on, as in a site.

**What runs:** the ones of the language, of the command line, of the FPM, and of
every extension that is in our packages.

**What does not run, and why:**

| What | Why |
| --- | --- |
| Extensions we do not make, and `cgi` and `phpdbg` | There is nothing of ours to test |
| The ones PHP calls slow | Time: they are few, and made to test limits |
| The ones that need the internet | They depend on sites of other people |
| The ones that need a database server | There is none for them. `pgsql` has a test of ours with a server ([extensions.md](extensions.md)) |
| The ones of Windows, of 32 bits and of other systems | PHP skips them by itself |

The log has all the reasons PHP gave to skip a test, and how many times.

**What fails:** each test that fails runs again alone, because some only fail
when the machine is busy. If it fails again, the CI is red, unless the test is in
`tests/packages/php-tests.txt` with the PHP lines, the systems and the reason why
it is not a defect of our packages. A test in that list that starts to pass is
also red: the list only has what is needed.

Most of that list is one thing: AlmaLinux does not accept signatures with SHA-1,
nor TLS 1.0 and 1.1, in any program. PHP follows the system, ours and any other.
Those tests run once more with a policy that accepts them
(`tests/packages/old-cryptography.cnf`), to show that nothing else is wrong.

## Where the results are

- **Logs:** the branch `ci-reports`, rewritten by every push that builds.
- **Packages:** in the releases ([channels.md](channels.md)). The ones at the bottom
  of the page of the run, for 7 days, are not signed and not for servers.

## Who may do what

| | Anyone | The maintainers |
| --- | --- | --- |
| Open a pull request | yes | yes |
| Run the CI on it | after a maintainer allows it | yes |
| Merge into `main` | no | with both checks green |
| Change `main` without a pull request | no | no |

- The jobs that compile can only **read** the repository.
- One job can write, and it only publishes the logs. It does not run for pull
  requests.
- Every action is pinned by the hash of its commit, and only the ones made by
  GitHub are used.
- The workflows `test` and `build` have no keys. What signs is apart, in two
  environments that only `main` can use; the one of `stable` waits for the
  approval of a maintainer ([signing.md](signing.md)).

### How the repository is set

Under **Settings → Actions → General**:

| Setting | Value |
| --- | --- |
| Actions permissions | Only ours and the ones created by GitHub |
| Require actions to be pinned to a full-length commit SHA | on |
| Approval for running fork pull request workflows | all external contributors |
| Workflow permissions | read only |

Under **Settings → Rules → Rulesets**, one active ruleset for the default
branch, with nobody in the bypass list:

- restrict deletions, and block force pushes;
- require a pull request before merging;
- require the status checks `test` and `build`.
