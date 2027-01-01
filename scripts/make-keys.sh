#!/usr/bin/env bash
# Makes the four keys: for each channel, one that signs the index and one that
# signs the packages.
#
#   scripts/make-keys.sh ~/xrpanel-php-keys
#
# The directory must not exist, nor be inside a repository. What is in private/
# never leaves it but to the secrets of GitHub and to the backup
# (scripts/backup-keys.sh). What is in public/ goes to keys/ in this repository.
# What to do with them is in docs/signing.md.
#
# Runs with the bash 3.2 of macOS. Needs gpg.
set -euo pipefail
umask 077

usage="usage: scripts/make-keys.sh <new directory> [year]"
keys="${1:?$usage}"
year="${2:-$(date +%Y)}"
repository="$(cd "$(dirname "$0")/.." && pwd -P)"

command -v gpg > /dev/null || { echo "gpg is not installed. On a Mac: brew install gnupg" >&2; exit 1; }
if [ -e "$keys" ]; then
    echo "$keys is there already, and a key is never written over" >&2
    exit 1
fi
mkdir -p "$keys"
keys="$(cd "$keys" && pwd -P)"
if git -C "$keys" rev-parse --git-dir > /dev/null 2>&1; then
    rmdir "$keys"
    echo "$keys is inside a repository: choose a place outside" >&2
    exit 1
fi

if [ -z "${XR_PHP:-}" ]; then
    (cd "$repository" && cargo build --quiet --locked)
    XR_PHP="$repository/target/debug/xr-php"
fi

# gpg refuses directories with long names, and leaves a program running.
home="$(mktemp -d /tmp/xr-gpg.XXXXXX)"
trap 'gpgconf --homedir "$home" --kill all > /dev/null 2>&1 || true; rm -rf "$home"' EXIT
gpg_() { gpg --homedir "$home" --batch --quiet --yes "$@"; }

for channel in testing stable; do
    private="$keys/private/$channel"
    public="$keys/public/$channel"
    mkdir -p "$private" "$public"
    "$XR_PHP" new-key --name "php-$channel-$year" \
        --private "$private/index.key" --public "$public/index.pub" > /dev/null
    # RSA, because the rpm of older systems knows no other. It does not expire:
    # rpm would refuse what is installed already.
    name="xrpanel PHP packages, $channel, $year"
    gpg_ --pinentry-mode loopback --passphrase '' --quick-generate-key "$name" rsa4096 sign never 2> /dev/null
    fingerprint="$(gpg_ --with-colons --list-secret-keys "$name" | awk -F: '$1 == "fpr" { print $10; exit }')"
    [ -n "$fingerprint" ]
    gpg_ --armor --export "$fingerprint" > "$public/packages.asc"
    gpg_ --armor --export-secret-keys "$fingerprint" > "$private/packages.key"
    cp "$home/openpgp-revocs.d/$fingerprint.rev" "$private/packages.revoke"
    echo "$channel: the index, $(cut -d ' ' -f 1 "$public/index.pub"); the packages, $fingerprint"
done

echo
echo "The private ones are in $keys/private. Make the backup now:"
echo "  scripts/backup-keys.sh $keys <file>"
