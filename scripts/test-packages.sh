#!/usr/bin/env bash
# Tests the packages of a system in clean containers.
#
#   scripts/test-packages.sh 8.4 almalinux-10
#
# Needs Docker on x86_64 and the packages (make packages).
set -euo pipefail
cd "$(dirname "$0")/.."

php="${1:?usage: scripts/test-packages.sh <php> <system>}"
system="${2:?usage: scripts/test-packages.sh <php> <system>}"
packages="$PWD/out/packages/$system"
image="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$image" ]

# inside IMAGE SCRIPT [docker options]
inside() {
    local image="$1" script="$2"
    shift 2
    echo "==> $script on $system"
    docker run --rm "$@" -e "PHP=$php" \
        -v "$packages:/packages:ro" -v "$PWD/tests/packages:/tests:ro" \
        "$image" bash "/tests/$script"
}

# The system the servers have. The network is for what the packages require
# from the system, and for nothing else.
inside "$image" base.sh --platform linux/amd64
# Where there is a compiler.
inside "xrpanel-php-build:$system" devel.sh --network=none
