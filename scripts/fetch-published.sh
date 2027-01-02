#!/usr/bin/env bash
# Brings the indexes that were published in a channel, to make the next one.
#
#   scripts/fetch-published.sh testing out/published
#
# The newest has to be there, signed by a key of the channel: with any other we
# would be signing what somebody else says was published. The older ones are only
# needed to go back, and one that a key of the past signed is left out.
set -euo pipefail

usage="usage: scripts/fetch-published.sh <channel> <directory>"
channel="${1:?$usage}"
into="${2:?$usage}"
cd "$(dirname "$0")/.."
base="${XR_BASE:-https://github.com/xrpanel/xrpanel-php/releases/download}"
xr_php() {
    # shellcheck disable=SC2086  # a command and its arguments
    ${XR_PHP:-cargo run --quiet --locked --} "$@"
}

rm -rf "$into"
mkdir -p "$into"
newest=yes
while IFS= read -r tag; do
    [ -n "$tag" ] || continue
    mkdir "$into/$tag"
    index="$into/$tag/index.json"
    for file in index.json index.json.sig; do
        curl --silent --show-error --fail --location --retry 5 --output "$into/$tag/$file" "$base/$tag/$file"
    done
    if said="$(xr_php check-index "$index" --past --channel "$channel" --trust "keys/$channel/index.pub" 2>&1)"; then
        echo "$tag: $said"
    elif [ "$newest" = yes ]; then
        echo "$tag: $said" >&2
        echo "the last index of $channel is not good: nothing can be published after it" >&2
        exit 1
    else
        echo "$tag: left out: $said"
        rm -rf "${into:?}/$tag"
    fi
    newest=no
done < <(bash scripts/last-published.sh "$channel")
