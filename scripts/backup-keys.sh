#!/usr/bin/env bash
# Puts the keys in one file that only opens with a passphrase, to keep away from
# this computer.
#
#   scripts/backup-keys.sh ~/xrpanel-php-keys ~/xrpanel-php-keys-2027.gpg
#
# It asks for the passphrase to close the file, and asks again to open it: a
# backup that does not open is not one. To get the keys back:
#
#   gpg --decrypt xrpanel-php-keys-2027.gpg | tar -x
#
# Runs with the bash 3.2 of macOS. Needs gpg. The tests give the passphrase in a
# file, XR_PASSPHRASE_FILE.
set -euo pipefail
umask 077

usage="usage: scripts/backup-keys.sh <directory of the keys> <new file>"
keys="${1:?$usage}"
file="${2:?$usage}"
[ -d "$keys/private" ] || { echo "there are no keys in $keys" >&2; exit 1; }
[ ! -e "$file" ] || { echo "$file is there already" >&2; exit 1; }

ask=()
if [ -n "${XR_PASSPHRASE_FILE:-}" ]; then
    ask=(--batch --pinentry-mode loopback --passphrase-file "$XR_PASSPHRASE_FILE")
else
    GPG_TTY="$(tty || true)"
    export GPG_TTY
fi
# Without the cache it asks every time, as it will when it is needed.
gpg_() { gpg --quiet --no-symkey-cache ${ask[@]+"${ask[@]}"} "$@"; }
names() { (cd "$keys" && find private public -type f | LC_ALL=C sort); }

echo "Choose a passphrase, and write it down somewhere that is not this computer."
tar -C "$keys" -cf - private public | gpg_ --symmetric --cipher-algo AES256 --output "$file"

echo "Now the same one, to see if the file opens."
opened="$(mktemp -d "${TMPDIR:-/tmp}/xr-keys.XXXXXX")"
trap 'rm -rf "$opened"' EXIT
gpg_ --decrypt "$file" | tar -C "$opened" -xf -
count=0
while IFS= read -r name; do
    cmp "$keys/$name" "$opened/$name"
    count=$((count + 1))
done < <(names)
[ "$count" -gt 0 ]
echo "$file: ok, $count files"
