#!/usr/bin/env bash
# Signs the packages in a directory, and checks that the signature is of the key
# everybody knows.
#
#   scripts/sign-packages.sh almalinux-10 out/signed keys/testing/packages.asc
#
# The private key is in the variable XR_PACKAGES_KEY. Needs Docker on x86_64. The
# container that has the key has no network. A package that is signed already gets
# this signature in place of the other, and nothing else in it changes.
set -euo pipefail
cd "$(dirname "$0")/.."

usage="usage: scripts/sign-packages.sh <system> <directory> <public key>"
system="${1:?$usage}"
directory="$(cd "${2:?$usage}" && pwd)"
public="$(cd "$(dirname "${3:?$usage}")" && pwd)/$(basename "$3")"
[ -n "${XR_PACKAGES_KEY:-}" ] || { echo "XR_PACKAGES_KEY has no key" >&2; exit 1; }
base="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$base" ]
image="xrpanel-php-sign:$system"

docker build --quiet --platform linux/amd64 --tag "$image" - > /dev/null << CONTAINERFILE
FROM $base
RUN dnf -y -q install findutils gnupg2 rpm-sign && dnf clean all
CONTAINERFILE
# Through the input, and not as an argument: those are seen by other programs.
printf '%s\n' "$XR_PACKAGES_KEY" | docker run --rm --interactive --network=none --platform linux/amd64 \
    -v "$directory:/packages" -v "$public:/public.asc:ro" -v "$PWD/scripts/sign.sh:/sign.sh:ro" \
    "$image" bash /sign.sh
