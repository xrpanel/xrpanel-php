#!/usr/bin/env bash
# scripts/plan.sh builds what changed, and builds everything when in doubt.
# Works in a small repository of its own. XR_PHP is the tool, already built.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
export XR_PHP="${XR_PHP:?the path of xr-php}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0

mkdir -p "$work/docs"
cp -R "$root/recipes" "$root/scripts" "$work/"
echo one > "$work/docs/one.md"
cd "$work"
save() {
    git add -A
    git -c user.name=test -c user.email=test@example.org commit -q -m "$1"
}
git init -q
save start
start="$(git rev-parse HEAD)"

# matrix SYSTEM...: every PHP line on these systems.
matrix() {
    local file php system found=""
    for file in recipes/versions/*.toml; do
        php="$(basename "$file" .toml)"
        for system in "$@"; do
            found="$found,{\"php\":\"$php\",\"system\":\"$system\"}"
        done
    done
    echo "{\"include\":[${found#,}]}"
}
both="$(matrix almalinux-10 almalinux-9)"
nine="$(matrix almalinux-9)"
nothing='{"include":[]}'

# expect NAME EXPECTED [commit]
expect() {
    local found
    found="$(bash scripts/plan.sh "${3:-}" 2> log)" || found="an error: $(cat log)"
    rm log
    if [ "$found" = "$2" ]; then
        echo "ok   $1"
    else
        echo "FAIL $1"
        echo "     expected $2"
        echo "     found    $found"
        failed=1
    fi
}

expect "without a commit, everything" "$both"
expect "with a commit that does not exist, everything" "$both" 0000000000000000000000000000000000000000
expect "nothing changed, nothing" "$nothing" "$start"

echo two > docs/two.md
echo "# a comment" >> recipes/base.toml
save documents
expect "a document and a comment, nothing" "$nothing" "$start"

sed -i.bak 's/^test_image = "docker/test_image = "example/' recipes/systems/almalinux-9.toml
rm recipes/systems/almalinux-9.toml.bak
save nine
expect "one system, only that one" "$nine" "$start"
expect "compared with itself, nothing" "$nothing" HEAD

echo "# changed" >> scripts/build-packages.sh
save script
expect "a script that builds, everything" "$both" HEAD~1

mkdir new
echo new > new/thing
save new
expect "something nobody knows, everything" "$both" HEAD~1

if [ "$failed" -ne 0 ]; then
    echo "plan-test: FAILED"
    exit 1
fi
echo "plan-test: ok"
