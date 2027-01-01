#!/usr/bin/env bash
# Tests, side by side, all the PHP lines that were made for a system, and the
# index of them all.
#
#   scripts/test-together.sh almalinux-10
#
# Needs Docker on x86_64 and the packages of two lines or more.
set -euo pipefail
cd "$(dirname "$0")/.."

system="${1:?usage: scripts/test-together.sh <system>}"
packages="$PWD/out/packages/$system"
image="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$image" ]
phps="$(find "$packages" -name 'xr-php[0-9]*-devel-*.rpm' |
    sed -n -E 's#.*/xr-php([0-9])([0-9]+)-devel-.*#\1.\2#p' | sort -uV | paste -sd' ' -)"

echo "==> together.sh on $system: PHP $phps"
docker run --rm --platform linux/amd64 -e "PHPS=$phps" \
    -v "$packages:/packages:ro" -v "$PWD/tests/packages:/tests:ro" \
    "$image" bash /tests/together.sh

# A rehearsal: it is of one system, and nobody signs it. Without a line there is
# no index, because the packages of that one would be missing.
lines="$(find recipes/versions -name '*.toml' -exec basename {} .toml \; | sort -V | paste -sd' ' -)"
if [ "$phps" != "$lines" ]; then
    echo "==> no index: only PHP $phps was made, of $lines"
    exit 0
fi
work="$PWD/out/work/$system-index"
mkdir -p "$work"
xr_php() { cargo run --quiet --locked -- "$@"; }
echo "==> index.sh on $system"
xr_php index --channel testing --system "$system" --packages "$packages" --into "$work/index.json" > "$work/new"
files=()
while IFS= read -r file; do files+=(--file "$file"); done < "$work/new"
xr_php check-index "$work/index.json" --channel testing "${files[@]}"
xr_php show-index "$work/index.json" > "$work/index"
docker run --rm --platform linux/amd64 \
    -v "$packages:/packages:ro" -v "$PWD/tests/packages:/tests:ro" -v "$work/index:/index:ro" \
    "$image" bash /tests/index.sh
