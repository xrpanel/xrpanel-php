#!/usr/bin/env bash
# Compiles a PHP line for a system and makes its packages, without network.
#
#   scripts/build-packages.sh 8.4 almalinux-10
#
# Needs Docker on x86_64, the source (make source) and the build image (make
# image). Our libraries are made first if they are not there (make libraries).
# The packages go to out/packages/<system>/.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/run-compile.sh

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
library_specs "$work" "$system" "$php"
outside_specs "$work" "$system" "$php"
while IFS= read -r library; do
    # The very version of the recipe: an older one may be there.
    version="$(sed -n -E 's/^(Version|Release): //p' "$work/$library.spec" | paste -sd- -)"
    if ! compgen -G "$packages/xr-lib-$library-devel-$version.*.rpm" > /dev/null; then
        bash scripts/build-libraries.sh "$system"
        break
    fi
done < "$work/libraries"

start=$SECONDS
run_compile "$work" "$system" php
echo "packages of PHP $php for $system, in $((SECONDS - start)) s:"
sizes "$packages/xr-php${php/./}"-*.rpm
