#!/usr/bin/env bash
# Makes what is published in a channel: signs the packages that were not published
# yet, and the index of all of them.
#
#   scripts/make-channel.sh testing out/packages out/published out/channel
#
# The arguments are the packages that were made, by system; the indexes that
# scripts/fetch-published.sh brought; and where to put the files, which has
# index.json, index.json.sig and files/<system>/. The private keys are in
# XR_INDEX_KEY and XR_PACKAGES_KEY. Needs Docker on x86_64.
set -euo pipefail

usage="usage: scripts/make-channel.sh <channel> <packages> <published> <new directory>"
channel="${1:?$usage}"
packages="${2:?$usage}"
published="${3:?$usage}"
into="${4:?$usage}"
cd "$(dirname "$0")/.."
trust="keys/$channel/index.pub"
xr_php() {
    # shellcheck disable=SC2086  # a command and its arguments
    ${XR_PHP:-cargo run --quiet --locked --} "$@"
}

[ ! -e "$into" ] || { echo "$into is there already" >&2; exit 1; }
mkdir -p "$into/files"
before=()
last=()
for index in "$published"/*/index.json; do
    [ -e "$index" ] || continue
    before+=(--published "$index")
done
newest="$(find "$published" -mindepth 1 -maxdepth 1 -type d -name "$channel-*" -exec basename {} \; | sort -t - -k 2 -rn | sed -n 1p)"
[ -z "$newest" ] || last=(--last "$published/$newest/index.json")

# Once to know which ones are new, and only those are signed; and once more with
# the files as they are after it.
index() {
    xr_php index --channel "$channel" --packages "$1" ${before[@]+"${before[@]}"} --into "$into/index.json"
}
index "$packages" > "$into/new"
count=0
while IFS= read -r file; do
    system="$(basename "$(dirname "$file")")"
    mkdir -p "$into/files/$system"
    cp "$file" "$into/files/$system/"
    count=$((count + 1))
done < "$into/new"
for directory in "$into"/files/*/; do
    [ -d "$directory" ] || continue
    bash "${XR_SIGN_PACKAGES:-scripts/sign-packages.sh}" "$(basename "$directory")" "$directory" "keys/$channel/packages.asc"
done
index "$into/files" > "$into/new"
[ "$(wc -l < "$into/new" | tr -d ' ')" = "$count" ] || { echo "the files to publish are not the ones that were signed" >&2; exit 1; }

xr_php sign-index "$into/index.json" --trust "$trust"
files=()
while IFS= read -r file; do files+=(--file "$file"); done < "$into/new"
xr_php check-index "$into/index.json" --channel "$channel" --trust "$trust" \
    ${last[@]+"${last[@]}"} ${files[@]+"${files[@]}"}
rm "$into/new"
echo "$channel: $count new packages"
