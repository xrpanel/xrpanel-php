#!/usr/bin/env bash
# Signs something with the keys of a channel, to see if they are the ones
# everybody knows. Nothing of it is published: the package is empty, and the index
# expired years ago.
#
#   scripts/test-keys.sh testing [keys]
#
# The private keys are in XR_INDEX_KEY and XR_PACKAGES_KEY. The second argument is
# where the public ones are. Needs Docker on x86_64.
set -euo pipefail
cd "$(dirname "$0")/.."

channel="${1:?usage: scripts/test-keys.sh <channel> [keys]}"
public="${2:-keys}/$channel"
for name in XR_INDEX_KEY XR_PACKAGES_KEY; do
    [ -n "${!name:-}" ] || { echo "$name has no key" >&2; exit 1; }
done
system=almalinux-10
base="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$base" ]
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/packages"

echo "==> the key of the packages"
docker run --rm --interactive --platform linux/amd64 -v "$work/packages:/made" "$base" bash << 'CONTAINER'
set -euo pipefail
dnf -y -q install rpm-build > /dev/null 2>&1 < /dev/null
cat > /tmp/proof.spec << 'SPEC'
Name: xr-lib-proof
Version: 1
Release: 1
Summary: To see if a key signs
License: Apache-2.0
%description
There is nothing inside.
%files
SPEC
rpmbuild -bb --quiet --target x86_64 --define '_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm' \
    --define '_rpmdir /made' /tmp/proof.spec > /tmp/log 2>&1 || { cat /tmp/log; exit 1; }
CONTAINER
bash scripts/sign-packages.sh "$system" "$work/packages" "$public/packages.asc"

echo "==> the key of the index"
file=xr-lib-proof-1-1.x86_64.rpm
size="$(wc -c < "$work/packages/$file" | tr -d ' ')"
digest="$(sha256sum "$work/packages/$file" | cut -d ' ' -f 1)"
cat > "$work/index.json" << JSON
{
  "kind": "xrpanel-php-index", "format": 1, "channel": "$channel", "number": 1,
  "created": "2020-01-01T00:00:00Z", "expires": "2020-01-02T00:00:00Z", "php": [],
  "packages": [{
    "name": "xr-lib-proof", "version": "1", "release": "1", "system": "$system", "arch": "x86_64",
    "kind": "library", "summary": "To see if a key signs", "default": false, "development": false,
    "license": "Apache-2.0", "needs": [], "place": "$channel-1", "file": "$file", "size": $size, "sha256": "$digest"
  }]
}
JSON
xr_php() { cargo run --quiet --locked -- "$@"; }
xr_php sign-index "$work/index.json" --trust "$public/index.pub"
# The signature is looked at before the dates: this refusal is what is expected.
if said="$(xr_php check-index "$work/index.json" --channel "$channel" --trust "$public/index.pub" 2>&1)"; then
    echo "an index that expired was accepted" >&2
    exit 1
fi
case "$said" in
    *"it expired on 2020-01-02T00:00:00Z"*) ;;
    *) echo "$said" >&2; exit 1 ;;
esac
echo "keys of $channel: ok"
