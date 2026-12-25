#!/usr/bin/env bash
# Tests the packages of a system in clean containers.
#
#   scripts/test-packages.sh 8.4 almalinux-10
#
# Needs Docker on x86_64 and the packages (make packages). Several PHP lines
# together are tested by scripts/test-together.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

php="${1:?usage: scripts/test-packages.sh <php> <system>}"
system="${2:?usage: scripts/test-packages.sh <php> <system>}"
packages="$PWD/out/packages/$system"
image="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$image" ]
work="out/work/$system-$php"
mkdir -p "$work"
cargo run --quiet --locked -- contents "$php" > "$work/contents"

# inside IMAGE SCRIPT [docker options]
inside() {
    local image="$1" script="$2"
    shift 2
    echo "==> $script on $system"
    docker run --rm "$@" -e "PHP=$php" \
        -v "$packages:/packages:ro" -v "$PWD/tests/packages:/tests:ro" \
        -v "$PWD/$work/contents:/contents:ro" \
        "$image" bash "/tests/$script"
}

# The system the servers have. The network is for what the packages require
# from the system, and in the last one for the PHP of Remi.
inside "$image" base.sh --platform linux/amd64
inside "$image" extensions.sh --platform linux/amd64
inside "$image" libraries.sh --platform linux/amd64
inside "$image" blocked.sh --platform linux/amd64
inside "$image" beside-remi.sh --platform linux/amd64
# Where there is a compiler, and what makes a package.
inside "xrpanel-php-build:$system" devel.sh --network=none
inside "xrpanel-php-build:$system" versions.sh --network=none
# The same packages with the next number, and the update to them.
upgrade="$PWD/out/upgrade/$system-$php"
mkdir -p "$upgrade"
inside "xrpanel-php-build:$system" repack.sh --network=none -v "$upgrade:/upgrade"
inside "$image" update.sh --platform linux/amd64 -v "$upgrade:/upgrade:ro"
