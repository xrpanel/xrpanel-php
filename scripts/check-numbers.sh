#!/usr/bin/env bash
# Did every package that changed since the last publication get a new number?
#
#   scripts/check-numbers.sh
#
# Needs the history of the repository, with its tags.
set -euo pipefail
cd "$(dirname "$0")/.."

tag="$(bash scripts/last-published.sh testing | sed -n 1p)"
if [ -z "$tag" ]; then
    echo "numbers: nothing was published yet"
    exit 0
fi
git cat-file -e "$tag^{commit}" 2> /dev/null ||
    git fetch --quiet --depth 1 "${XR_REPOSITORY:-https://github.com/xrpanel/xrpanel-php.git}" "refs/tags/$tag:refs/tags/$tag"
old="$(mktemp -d)"
trap 'rm -rf "$old"' EXIT
git archive "$tag" recipes | tar -x -C "$old"
echo "compared with $tag"
# shellcheck disable=SC2086  # a command and its arguments
${XR_PHP:-cargo run --quiet --locked --} numbers --published "$old/recipes"
