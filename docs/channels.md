# The channels

| Channel | What is in it | Who publishes |
| --- | --- | --- |
| `testing` | What passed every test on `main` | The CI, by itself |
| `stable` | What was in `testing` and a maintainer approved | Nobody yet |

**`testing` is for trying.** Nobody looked at it before it went out.

## Where the files are

In the [releases](https://github.com/xrpanel/xrpanel-php/releases) of this
repository:

| Release | What is in it |
| --- | --- |
| `testing` | `index.json` and `index.json.sig`: always the last ones |
| `testing-12` | The packages that were new in the index number 12, and that index |

Each package in the index says in which release it is, in `place`, so its address
is

```
https://github.com/xrpanel/xrpanel-php/releases/download/<place>/<file>
```

A package is published once, and never replaced: number 13 points to the files of
number 12 that did not change.

`index.json` and its signature are two files, and GitHub changes one after the
other. Who gets one of each sees a signature that is not good: wait a few seconds
and get both again.

## Getting packages by hand

With `xr-php` ([build.md](build.md)) and the public keys of this repository:

```bash
base=https://github.com/xrpanel/xrpanel-php/releases/download
curl -fLO "$base/testing/index.json"
curl -fLO "$base/testing/index.json.sig"
xr-php check-index index.json --channel testing --trust keys/testing/index.pub
xr-php index-files index.json --system almalinux-10
```

Then, for each package, the download, and the check before it is installed:

```bash
curl -fLO "$base/<place>/<file>"
xr-php check-index index.json --channel testing --trust keys/testing/index.pub --file <file>
sudo rpm --import keys/testing/packages.asc
sudo dnf install --setopt=localpkg_gpgcheck=1 ./<file>
```

`scripts/check-channel.sh testing almalinux-10` does all of this in a container.

## How something gets to `testing`

When something gets to `main`, the workflow `build`:

1. **Builds and tests** what changed since the last publication, and not only since
   the last push: what did not get out for any reason is built again.
2. **Signs** the packages that are new, and the index. This job has the keys, and
   cannot write in the repository.
3. **Publishes**. This job can write, and has no keys. The release is a draft until
   every file is there.
4. **Does what a server does**, on each system, with nothing but the public
   address: downloads, checks, and installs every PHP line with its extensions.

If anything fails, what was published before goes on being good.

### A package that changes gets a new number

What was published does not change, so a change under the same number would reach
nobody. `scripts/check-numbers.sh`, in the CI, compares the recipes with the ones
of the last publication, and refuses it:

```
xr-php84-redis on almalinux-9 changed, and its number is still 6.4.0-1: raise its release
```

The number is the `release` of the recipe: of the version, for PHP and everything
that comes with it; of the extension or of the library, for the others. It goes
back to 1 when the version changes.

It does not see what is not in a recipe: another compiler in the build image, for
instance. To bring that to who has the package, raise the `release` too.

### When the index expires

It is good for 30 days. If nothing changes for that long, start the workflow
`build` by hand, on `main`: the same packages, in a new index.

## When something goes wrong

| What happened | What to do |
| --- | --- |
| A job after `build` failed | Start it again. If it says that the number was published already, start the whole workflow by hand, on `main` |
| It says that `main` is somewhere else | Nothing: what came after it publishes |
| The last index is not good | Somebody changed a file of a release. Nothing can be published until the release with the highest number has its `index.json` and `index.json.sig` back; they are the same as the ones in `testing` |
| A package is bad | Undo the change in the recipe, and raise the `release`: the next number reaches everybody |
