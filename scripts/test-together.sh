#!/usr/bin/env bash
# Tests, side by side, all the PHP lines that were made for a system, and
# then what is published of them.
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

bash scripts/test-index.sh "$system"
