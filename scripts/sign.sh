#!/usr/bin/env bash
# What scripts/sign-packages.sh runs in the container: signs what is in
# /packages with the private key that comes in the input.
set -euo pipefail

GNUPGHOME="$(mktemp -d)"
export GNUPGHOME
trap 'gpgconf --kill all > /dev/null 2>&1 || true; rm -rf "$GNUPGHOME"' EXIT
fingerprints() { awk -F: '$1 == "fpr" { print $10 }'; }

if ! gpg --batch --quiet --import; then
    echo "what is in XR_PACKAGES_KEY is not a private key of OpenPGP: nothing was signed" >&2
    exit 1
fi
ours="$(gpg --batch --with-colons --list-secret-keys | fingerprints)"
# There are two while a new one takes the place of the other.
known="$(gpg --batch --with-colons --show-keys /public.asc | fingerprints)"
if [ -z "$ours" ] || ! grep -qxF "$ours" <<< "$known"; then
    echo "the private key is ${ours:-none}, and the public ones are ${known:-none}: nothing was signed" >&2
    exit 1
fi

mapfile -t files < <(find /packages/ -name '*.rpm' | LC_ALL=C sort)
[ "${#files[@]}" -gt 0 ] || { echo "there are no packages to sign" >&2; exit 1; }
rpmsign --define "_gpg_name $ours" --define '_gpg_digest_algo sha256' --resign "${files[@]}" \
    > "$GNUPGHOME/signing" 2>&1 || { cat "$GNUPGHOME/signing" >&2; exit 1; }

# As who downloads them, that knows only the public key.
database="$(mktemp -d)"
rpmkeys --dbpath "$database" --import /public.asc
rpmkeys --dbpath "$database" --checksig "${files[@]}" > "$GNUPGHOME/checked" || true
good="$(grep -c ': digests signatures OK$' "$GNUPGHOME/checked" || true)"
if [ "$good" != "${#files[@]}" ]; then
    grep -v ': digests signatures OK$' "$GNUPGHOME/checked" >&2 || true
    echo "only $good of ${#files[@]} packages have a good signature" >&2
    exit 1
fi
echo "signed: ${#files[@]} packages, by $ours"
