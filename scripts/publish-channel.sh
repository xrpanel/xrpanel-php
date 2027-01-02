#!/usr/bin/env bash
# Publishes what scripts/make-channel.sh made: the new packages in a release of
# their own, testing-12, and then the index in the release that is always the
# same, testing.
#
#   scripts/publish-channel.sh testing out/channel <commit>
#
# Needs gh, with the right to write. It has no key: everything is signed already,
# and is checked once more before it goes out.
set -euo pipefail

usage="usage: scripts/publish-channel.sh <channel> <directory> <commit>"
channel="${1:?$usage}"
made="${2:?$usage}"
commit="${3:?$usage}"
cd "$(dirname "$0")/.."
repository="${XR_REPOSITORY:-https://github.com/xrpanel/xrpanel-php.git}"
index="$made/index.json"

files=()
checks=()
while IFS= read -r file; do
    files+=("$file")
    checks+=(--file "$file")
done < <(find "$made/files" -name '*.rpm' | LC_ALL=C sort)
# shellcheck disable=SC2086  # a command and its arguments
${XR_PHP:-cargo run --quiet --locked --} check-index "$index" --channel "$channel" \
    --trust "keys/$channel/index.pub" ${checks[@]+"${checks[@]}"}
number="$(sed -n 's/^  "number": \([0-9]*\),$/\1/p' "$index")"
[ -n "$number" ]
tag="$channel-$number"

# One that took longer than the next one would bring back older packages.
if [ "$(git ls-remote "$repository" refs/heads/main | cut -f 1)" != "$commit" ]; then
    echo "main is not at $commit any more: what came after it publishes"
    exit 0
fi
if bash scripts/last-published.sh "$channel" "$repository" | grep -qx "$tag"; then
    echo "$tag was published already: start again, so the number is the next one" >&2
    exit 1
fi

# What a publication that stopped halfway left behind. Nobody saw it.
if [ "$(gh release view "$tag" --json isDraft --jq .isDraft 2> /dev/null || true)" = true ]; then
    gh release delete "$tag" --yes
fi
notes="$(mktemp)"
trap 'rm -f "$notes"' EXIT
{
    echo "The packages that are new in number $number of \`$channel\`, and its index."
    echo "How to check them is in docs/channels.md."
    echo
    for file in ${files[@]+"${files[@]}"}; do echo "- \`$(basename "$file")\`"; done
} > "$notes"
# A draft until everything is there: whoever sees the release sees all of it.
gh release create "$tag" --draft --prerelease --target "$commit" --title "$tag" --notes-file "$notes" \
    "$index" "$index.sig"
for ((i = 0; i < ${#files[@]}; i += 20)); do
    gh release upload "$tag" "${files[@]:i:20}"
done
gh release edit "$tag" --draft=false --prerelease

if ! gh release view "$channel" > /dev/null 2>&1; then
    gh release create "$channel" --prerelease --target "$commit" --title "The index of $channel" \
        --notes "Always the last index of \`$channel\`. The packages are in the releases it names: docs/channels.md."
fi
gh release upload "$channel" "$index" "$index.sig" --clobber
[ -z "${GITHUB_OUTPUT:-}" ] || echo "number=$number" >> "$GITHUB_OUTPUT"
echo "$tag: published, with ${#files[@]} packages"
