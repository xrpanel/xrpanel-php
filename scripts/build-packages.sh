#!/usr/bin/env bash
# Compiles a PHP line for a system and makes its packages, without network.
#
#   scripts/build-packages.sh 8.4 almalinux-10
#
# Needs Docker on x86_64, the source (make source) and the build image (make
# image). The packages go to out/packages/<system>/.
set -euo pipefail
cd "$(dirname "$0")/.."

php="${1:?usage: scripts/build-packages.sh <php> <system>}"
system="${2:?usage: scripts/build-packages.sh <php> <system>}"
sources="out/sources/$php"
packages="out/packages/$system"
work="out/work/$system-$php"
[ -d "$sources" ] || { echo "no source in $sources: run make source PHP=$php" >&2; exit 1; }
mkdir -p "$packages" "$work"

# Checked again here: whatever is compiled was checked by who compiles it.
cargo run --quiet --locked -- source "$php" --from "$sources" --into "$work/sources"
cargo run --quiet --locked -- spec "$php" "$system" > "$work/php.spec"
# The libraries of ours it uses come first, in this order.
cargo run --quiet --locked -- libraries "$php" > "$work/libraries"
while IFS= read -r library; do
    cargo run --quiet --locked -- library-spec "$library" "$system" > "$work/$library.spec"
done < "$work/libraries"

start=$SECONDS
if ! docker run --rm --network=none \
    -v "$PWD/$work:/work:ro" -v "$PWD/$packages:/packages" \
    -v "$PWD/scripts/compile.sh:/compile.sh:ro" \
    "xrpanel-php-build:$system" bash /compile.sh > "$work/build.log" 2>&1; then
    grep -n -m5 -E ' error: |^error: |undefined reference' "$work/build.log" >&2 || true
    tail -n 40 "$work/build.log" >&2
    echo "packages: FAILED ($(grep '^==> ' "$work/build.log" | tail -n 1)), the whole log is in $work/build.log" >&2
    exit 1
fi
echo "packages of PHP $php for $system, in $((SECONDS - start)) s:"
for file in "$packages"/*.rpm; do
    size="$(wc -c < "$file")"
    printf '  %6s KiB  %s\n' "$((size / 1024))" "${file##*/}"
done
