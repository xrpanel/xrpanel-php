#!/usr/bin/env bash
# Compiles our libraries for a system and makes their packages, without
# network. They are the same for every PHP line, so this is done once.
#
#   scripts/build-libraries.sh almalinux-10
#
# Needs Docker on x86_64 and the build image (make image). Brings the source by
# itself. The packages go to out/packages/<system>/.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/run-compile.sh

system="${1:?usage: scripts/build-libraries.sh <system>}"
sources="out/sources/libraries"
work="out/work/$system-libraries"
mkdir -p "out/packages/$system" "$work"

cargo run --quiet --locked -- source --into "$sources"
# Checked again: whatever is compiled was checked by who compiles it.
cargo run --quiet --locked -- source --from "$sources" --into "$work/sources"
library_specs "$work" "$system"

start=$SECONDS
run_compile "$work" "$system" libraries
echo "our libraries for $system, in $((SECONDS - start)) s:"
sizes "out/packages/$system"/xr-lib-*.rpm
