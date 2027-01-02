#!/usr/bin/env bash
# A rehearsal of what is published: signs the packages of a system, makes their
# index, signs it, and checks everything as who downloads it has to. The keys are
# made here and end here.
#
#   scripts/test-index.sh almalinux-10
#
# Needs Docker on x86_64, gpg, and the packages of every PHP line: without one of
# them there is no index, and nothing is tested.
set -euo pipefail
cd "$(dirname "$0")/.."

system="${1:?usage: scripts/test-index.sh <system>}"
packages="$PWD/out/packages/$system"
for recipe in recipes/versions/*.toml; do
    line="$(basename "$recipe" .toml)"
    if ! compgen -G "$packages/xr-php${line/./}-devel-*.rpm" > /dev/null; then
        echo "==> no index for $system: PHP $line was not made"
        exit 0
    fi
done

image="$(sed -n 's/^test_image = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
[ -n "$image" ]
work="$PWD/out/work/$system-index"
rm -rf "$work"
mkdir -p "$work/stranger"
outside="$(mktemp -d)"
trap 'rm -rf "$outside"' EXIT
cargo build --quiet --locked
xr_php="$PWD/target/debug/xr-php"

echo "==> keys for this rehearsal"
XR_PHP="$xr_php" bash scripts/make-keys.sh "$outside/keys" > /dev/null
private="$outside/keys/private"
public="$outside/keys/public"

echo "==> the packages are signed"
cp -R "$packages" "$work/signed"
XR_PACKAGES_KEY="$(cat "$private/testing/packages.key")" \
    bash scripts/sign-packages.sh "$system" "$work/signed" "$public/testing/packages.asc"
# One that somebody else signed, with a good key that is not the one.
cp "$packages"/xr-php84-gmp-*.rpm "$work/stranger/"
XR_PACKAGES_KEY="$(cat "$private/stable/packages.key")" \
    bash scripts/sign-packages.sh "$system" "$work/stranger" "$public/stable/packages.asc"
if XR_PACKAGES_KEY="$(cat "$private/stable/packages.key")" \
    bash scripts/sign-packages.sh "$system" "$work/stranger" "$public/testing/packages.asc" 2> /dev/null; then
    echo "FAIL it signed with a key that is not the one of the channel"
    exit 1
fi

echo "==> the index, of the files as they are now"
index="$work/index.json"
"$xr_php" index --channel testing --system "$system" --packages "$work/signed" --into "$index" > "$work/new"
XR_INDEX_KEY="$(cat "$private/testing/index.key")" "$xr_php" sign-index "$index" --trust "$public/testing/index.pub"
files=()
while IFS= read -r file; do files+=(--file "$file"); done < "$work/new"
"$xr_php" check-index "$index" --channel testing --trust "$public/testing/index.pub" "${files[@]}"
if "$xr_php" check-index "$index" --channel testing --trust "$public/stable/index.pub" 2> /dev/null; then
    echo "FAIL the index was accepted with the key of another channel"
    exit 1
fi
"$xr_php" show-index "$index" > "$work/index"

inside() {
    docker run --rm --platform linux/amd64 -v "$work/signed:/packages:ro" \
        -v "$PWD/tests/packages:/tests:ro" "$@"
}
echo "==> index.sh on $system"
inside -v "$work/index:/index:ro" "$image" bash /tests/index.sh
echo "==> signatures.sh on $system"
inside -v "$packages:/unsigned:ro" -v "$work/stranger:/stranger:ro" \
    -v "$public/testing/packages.asc:/public.asc:ro" "$image" bash /tests/signatures.sh
echo "==> channel.sh on $system"
inside -v "$public/testing/packages.asc:/public.asc:ro" "$image" bash /tests/channel.sh

echo "==> test-keys.sh, as with the real ones"
XR_INDEX_KEY="$(cat "$private/stable/index.key")" XR_PACKAGES_KEY="$(cat "$private/stable/packages.key")" \
    bash scripts/test-keys.sh stable "$public"
for wrong in index packages; do
    index_of=stable packages_of=stable
    case "$wrong" in index) index_of=testing ;; *) packages_of=testing ;; esac
    if XR_INDEX_KEY="$(cat "$private/$index_of/index.key")" \
        XR_PACKAGES_KEY="$(cat "$private/$packages_of/packages.key")" \
        bash scripts/test-keys.sh stable "$public" > /dev/null 2>&1; then
        echo "FAIL stable took the key of the $wrong of testing"
        exit 1
    fi
done
