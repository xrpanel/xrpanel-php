#!/usr/bin/env bash
# Says what has to be built because of what changed since a commit, as a matrix
# of GitHub Actions.
#
#   scripts/plan.sh [commit]
#
# Without a commit, or with one that does not exist here, everything is built:
# when in doubt it builds too much, and never too little.
set -euo pipefail
cd "$(dirname "$0")/.."

before="${1:-}"
plan() {
    # shellcheck disable=SC2086  # a command and its arguments
    ${XR_PHP:-cargo run --quiet --locked --} plan "$@"
}

if [ -z "$before" ] || ! git cat-file -e "$before^{commit}" 2> /dev/null; then
    echo "nothing to compare with: everything is built" >&2
    plan
    exit
fi

# What does not go into a package. Everything that is not here, and is not a
# recipe, builds everything: a new script is not forgotten by this list.
apart='^(docs/|keys/|[^/]*\.md$|LICENSE$|\.gitignore$|\.shellcheckrc$|rustfmt\.toml$'
apart="$apart"'|\.github/workflows/(test|keys)\.yml$|scripts/guard\.sh$|tests/[^/]*\.sh$)'
others="$(git diff --name-only "$before" HEAD | grep -Ev "$apart" | grep -v '^recipes/' || true)"
if [ -n "$others" ]; then
    {
        echo "changed outside the recipes, so everything is built:"
        while IFS= read -r file; do echo "  $file"; done <<< "$others"
    } >&2
    plan
    exit
fi

old="$(mktemp -d)"
trap 'rm -rf "$old"' EXIT
git archive "$before" recipes | tar -x -C "$old"
plan --since "$old/recipes"
