#!/usr/bin/env bash
# Puts the private keys in the secrets of GitHub, each one in the environment of
# its channel, and starts the workflow that proves them.
#
#   scripts/set-secrets.sh ~/xrpanel-php-keys
#
# Only the maintainer runs it, on the computer with the keys: docs/signing.md.
# Before anything is sent, each key is compared with the public one in keys/. No
# key is ever shown.
#
# Runs with the bash 3.2 of macOS. Needs gpg and gh, the program of GitHub.
set -euo pipefail

keys="${1:?usage: scripts/set-secrets.sh <directory of the keys> [repository]}"
repository="${2:-xrpanel/xrpanel-php}"
keys="$(cd "$keys" && pwd -P)"
cd "$(dirname "$0")/.."
for program in gpg gh; do
    command -v "$program" > /dev/null || { echo "$program is not installed. On a Mac: brew install $program" >&2; exit 1; }
done

fingerprint() { gpg --batch --with-colons --show-keys "$1" 2> /dev/null | awk -F: '$1 == "fpr" { print $10; exit }'; }
refuse() { echo "$1: nothing was sent" >&2; exit 1; }

for channel in testing stable; do
    private="$keys/private/$channel"
    for file in index.key packages.key; do
        [ -s "$private/$file" ] || refuse "there is no $private/$file"
    done
    name="$(sed -n 's/^key_id=//p' "$private/index.key")"
    if [ -z "$name" ] || ! grep -q "^$name " "keys/$channel/index.pub"; then
        refuse "$private/index.key is not the key of the index of $channel"
    fi
    mark="$(fingerprint "$private/packages.key")"
    if [ -z "$mark" ] || [ "$mark" != "$(fingerprint "keys/$channel/packages.asc")" ]; then
        refuse "$private/packages.key is not the key of the packages of $channel"
    fi
done
echo "the four keys are the ones of this repository"

if ! gh auth status --hostname github.com > /dev/null 2>&1; then
    gh auth login --hostname github.com --git-protocol https --skip-ssh-key --web
fi
for channel in testing stable; do
    # From the file, and not as an argument: those are seen by other programs.
    gh secret set INDEX_KEY --env "$channel" --repo "$repository" < "$keys/private/$channel/index.key"
    gh secret set PACKAGES_KEY --env "$channel" --repo "$repository" < "$keys/private/$channel/packages.key"
    echo "$channel: the two secrets are there"
done

gh workflow run keys.yml --ref main --repo "$repository"
echo
echo "The proof started. Approve the part of stable at"
echo "  https://github.com/$repository/actions/workflows/keys.yml"
