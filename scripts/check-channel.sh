#!/usr/bin/env bash
# Does what a server does with a channel, with nothing but what everybody sees:
# downloads the index, checks it, downloads the packages of a system, checks them,
# and installs them where only signed packages are taken.
#
#   scripts/check-channel.sh testing almalinux-10 [number]
#
# With a number, it has to be that index or a later one. Needs Docker on x86_64.
set -euo pipefail

usage="usage: scripts/check-channel.sh <channel> <system> [number]"
channel="${1:?$usage}"
system="${2:?$usage}"
number="${3:-0}"
cd "$(dirname "$0")/.."
base="${XR_BASE:-https://github.com/xrpanel/xrpanel-php/releases/download}"
image="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$image" ]
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/packages"
fetch() { curl --silent --show-error --fail --location --retry 5 --output "$1" "$base/$2"; }
xr_php() {
    # shellcheck disable=SC2086  # a command and its arguments
    ${XR_PHP:-cargo run --quiet --locked --} "$@"
}

# The index and its signature are two files, and who comes between the two gets
# one of each. Then it is enough to come back.
good() {
    fetch "$work/index.json" "$channel/index.json" && fetch "$work/index.json.sig" "$channel/index.json.sig" &&
        xr_php check-index "$work/index.json" --channel "$channel" --trust "keys/$channel/index.pub" &&
        [ "$(sed -n 's/^  "number": \([0-9]*\),$/\1/p' "$work/index.json")" -ge "$number" ]
}
for attempt in 1 2 3 4 5 6; do
    if good; then break; fi
    if [ "$attempt" = 6 ]; then
        echo "the index of $channel is not good, or is older than number $number" >&2
        exit 1
    fi
    sleep "${XR_WAIT:-20}"
done

files=()
while IFS= read -r place; do
    fetch "$work/packages/$(basename "$place")" "$place"
    files+=(--file "$work/packages/$(basename "$place")")
done < <(xr_php index-files "$work/index.json" --system "$system")
[ "${#files[@]}" -gt 0 ]
xr_php check-index "$work/index.json" --channel "$channel" --trust "keys/$channel/index.pub" "${files[@]}"
docker run --rm --platform linux/amd64 -v "$work/packages:/packages:ro" -v "$PWD/tests/packages:/tests:ro" \
    -v "$PWD/keys/$channel/packages.asc:/public.asc:ro" "$image" bash /tests/channel.sh
