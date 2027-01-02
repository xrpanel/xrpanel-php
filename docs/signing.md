# The signatures

Two things are signed, because two programs look:

| What | How | Who checks |
| --- | --- | --- |
| The index | ed25519, in a file next to it | The panel, before it reads anything in it ([index-format.md](index-format.md)) |
| Each package | OpenPGP, RSA of 4096 bits, inside the package | `rpm` and `dnf`, in the server |

**Each channel has its own**, so there are four keys. The ones of `testing` sign
by themselves, when the tests pass. The ones of `stable` only sign after a
person says so. Whoever got hold of `testing` could not publish in `stable`, and
none of these keys can publish a version of the panel: those are others.

A package in `stable` is the one that was in `testing`, to the last byte of what
is inside. Only the signature is another.

RSA is for the packages because the `rpm` of older systems knows no other. The
keys do not expire: an expired key would make `rpm` refuse what is installed
already. What expires is the index.

## Where the keys are

| | |
| --- | --- |
| The public ones | In this repository, in `keys/testing/` and `keys/stable/`: `index.pub` and `packages.asc` |
| The private ones | In the secrets of two environments of GitHub, `testing` and `stable`, and in a backup that is not in any computer |

| Channel | The index | The packages |
| --- | --- | --- |
| `testing` | `php-testing-2027` | `F23F0078B61A916A2B286880050E3B311A5C7670` |
| `stable` | `php-stable-2027` | `B10F680A9DBAA9311A8D113876CB00D679104F8D` |

Nobody can read a secret of GitHub back, not even who wrote it. **The backup is
the only copy.** `scripts/guard.sh` refuses private keys in the repository.

## Making them

On a computer of the maintainer, once. It needs `gpg` (on a Mac,
`brew install gnupg`).

```bash
bash scripts/make-keys.sh ~/xrpanel-php-keys 2027
bash scripts/backup-keys.sh ~/xrpanel-php-keys ~/xrpanel-php-keys-2027.gpg
```

The second one asks for a passphrase twice: to close the backup, and to see if it
opens. Keep the file in two places that are not this computer, such as a USB
drive and a password manager, and the passphrase apart from them.

To get the keys back:

```bash
gpg --decrypt xrpanel-php-keys-2027.gpg | tar -x
```

## In GitHub

Under **Settings → Environments** there are two, and each one has two secrets,
`INDEX_KEY` and `PACKAGES_KEY`: the whole text of `index.key` and of
`packages.key`, of that channel.

| | `testing` | `stable` |
| --- | --- | --- |
| Deployment branches | only `main` | only `main` |
| Required reviewers | none | a maintainer |
| Allow administrators to bypass | off | off |

So no other branch, and no pull request, can use a key; and nothing is signed for
`stable` before somebody presses a button.

Once the environments are there, the maintainer puts the keys in them, and starts
the proof below, with one command. It compares each key with the public one
before it sends anything, and there is nothing to copy and paste:

```bash
bash scripts/set-secrets.sh ~/xrpanel-php-keys
```

The workflow `keys` shows that the secrets are the right ones. Start it by hand,
on `main`, each time a secret changes: it signs an empty package and an index that
expired in 2020, checks them with the public keys above, and keeps nothing.

## Signing

```bash
XR_PACKAGES_KEY="..." bash scripts/sign-packages.sh almalinux-10 <directory> keys/testing/packages.asc
XR_INDEX_KEY="..." xr-php sign-index index.json --trust keys/testing/index.pub
```

- **The packages first**, and then the index, which has their digests.
- **Each one checks what it did**, with the public key of the repository. A key
  that is not of the channel signs nothing.
- The container that signs the packages has no network.

## Changing a key

Each channel may have two keys at the same time, the old one and the new one.

1. Make the new one, and put its public half next to the old one: one more line
   in `index.pub`, one more key in `packages.asc`.
2. Publish it, and wait until the servers know it: the panel brings the public
   keys with it.
3. Change the secret in GitHub. From here on the new one signs.
4. Take the old one out.

| What happened | What to do |
| --- | --- |
| It is time for a new one | The four steps, with no hurry |
| **The key is lost**, and nobody else has it | The same, but nothing can be published until the servers know the new one. What is installed goes on. This is what the backup is for |
| **Somebody else may have it** | Change the secret and take the old one out of the next version of the panel, at once. Until a server is updated, it believes what that key signs. `packages.revoke`, in the backup, says to the world that the key of the packages is no longer good |

## How it is tested

With keys made for each test. Only the workflow `keys` uses the real ones:

- `tests/keys-test.sh`: the scripts above, and that the backup gives everything
  back;
- `crates/xr-php/tests/keys.rs`: a changed byte, a key with the same name, a key
  nobody knows, two keys at the same time;
- `scripts/test-keys.sh`, that the workflow `keys` runs with the real ones, and the
  CI with others, and with the wrong ones;
- `scripts/test-index.sh`, in the CI, on each system: all packages are signed and
  installed in a server that only takes signed ones. One without a signature and
  one of another key are refused, and nothing inside a package changed.
