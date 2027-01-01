#!/usr/bin/env bash
# The scripts of the keys: what they make is what the others need, a key is never
# written over nor left in a repository, and the backup opens.
set -u
cd "$(dirname "$0")/.." || exit 2

if ! command -v gpg > /dev/null; then
    [ -z "${CI:-}" ] || { echo "keys-test: the CI has to have gpg"; exit 1; }
    echo "keys-test: gpg is not installed, nothing was tested (the CI does it)"
    exit 0
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0
# expect yes|no NAME COMMAND...
expect() {
    local wanted="$1" name="$2" got=no
    shift 2
    if "$@" > "$work/log" 2>&1; then got=yes; fi
    if [ "$got" = "$wanted" ]; then
        echo "ok   $name"
    else
        echo "FAIL $name"
        sed 's/^/     /' "$work/log"
        failed=1
    fi
}
keys="$work/keys"
modes() { find "$keys/private" ! -perm 700 ! -perm 600 | grep . ; }
apart() { [ "$(cat "$keys"/public/*/"$1" | grep -v '^ *$' | sort | uniq -d | grep -cv -- '^-----')" = 0 ]; }
fingerprint() { gpg --batch --with-colons --show-keys "$1" 2> /dev/null | awk -F: '$1 == "fpr" { print $10; exit }'; }
pair() { [ -n "$(fingerprint "$keys/public/$1/packages.asc")" ] &&
    [ "$(fingerprint "$keys/public/$1/packages.asc")" = "$(fingerprint "$keys/private/$1/packages.key")" ]; }
strong() { gpg --batch --show-keys "$keys/public/$1/packages.asc" 2> /dev/null | grep -q '^pub *rsa4096 .*\[SC\]$'; }
private_in() { grep -rlE 'PRIVATE KEY|pkcs8=' "$1"; }

expect yes "the keys are made" bash scripts/make-keys.sh "$keys" 2027
expect no "nobody else can read the private ones" modes
for channel in testing stable; do
    expect yes "$channel has a name of its own" grep -q "^php-$channel-2027 " "$keys/public/$channel/index.pub"
    expect yes "$channel: the two halves of the key of the packages" pair "$channel"
    expect yes "$channel: RSA of 4096 bits, that does not expire" strong "$channel"
done
expect yes "the two channels have nothing in common" apart index.pub
expect no "nothing private is with the public ones" private_in "$keys/public"
expect no "they are never written over" bash scripts/make-keys.sh "$keys" 2027
git init -q "$work/repository"
expect no "nor made inside a repository" bash scripts/make-keys.sh "$work/repository/keys" 2027
expect no "and nothing is left there" test -e "$work/repository/keys"

echo "a long passphrase" > "$work/passphrase"
export XR_PASSPHRASE_FILE="$work/passphrase"
expect yes "the backup is made, and opens" bash scripts/backup-keys.sh "$keys" "$work/backup.gpg"
expect no "it says nothing of what is inside" grep -aqE 'PRIVATE|pkcs8|php-stable' "$work/backup.gpg"
restore() { mkdir "$work/back" && gpg --batch --quiet --pinentry-mode loopback --passphrase-file "$1" \
    --no-symkey-cache --decrypt "$work/backup.gpg" | tar -C "$work/back" -x && diff -r "$keys" "$work/back"; }
echo "another" > "$work/other"
expect no "another passphrase does not open it" restore "$work/other"
rm -rf "$work/back"
expect yes "the right one gives everything back" restore "$work/passphrase"
expect no "a backup is never written over" bash scripts/backup-keys.sh "$keys" "$work/backup.gpg"

# The ones of this repository, that everybody knows.
keys="$work/ours"
mkdir "$keys"
cp -R keys "$keys/public"
fingerprints() { gpg --batch --with-colons --show-keys "$1" 2> /dev/null | awk -F: '$1 == "fpr" { print $10 }'; }
named() { fingerprints "$1" | grep . && ! fingerprints "$1" | grep -vxFf <(grep -oE '[0-9A-F]{40}' docs/signing.md); }
expect no "ours: nothing private" private_in keys
for channel in testing stable; do
    expect yes "ours, $channel: RSA of 4096 bits, that does not expire" strong "$channel"
    expect yes "ours, $channel: docs/signing.md has its fingerprint" named "keys/$channel/packages.asc"
done
expect yes "ours: the two channels have nothing in common" apart index.pub
same_packages() { comm -12 <(fingerprints keys/testing/packages.asc | sort) <(fingerprints keys/stable/packages.asc | sort) | grep .; }
expect no "ours: not for the packages either" same_packages

if [ "$failed" -ne 0 ]; then
    echo "keys-test: FAILED"
    exit 1
fi
echo "keys-test: ok"
