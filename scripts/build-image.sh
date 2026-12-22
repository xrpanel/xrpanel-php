#!/usr/bin/env bash
# Makes the image the packages of a system are compiled in, from the recipes,
# and checks it.
#
#   scripts/build-image.sh almalinux-10
#
# Needs Docker on x86_64. The image stays on this machine, under the name
# xrpanel-php-build:<system>.
set -euo pipefail
cd "$(dirname "$0")/.."

system="${1:?usage: scripts/build-image.sh <system>}"
image="xrpanel-php-build:$system"
mkdir -p out/images

cargo run --quiet --locked -- containerfile "$system" > "out/images/$system.Containerfile"
docker build --tag "$image" - < "out/images/$system.Containerfile"

# From here on without network, as every build will be.
inside() { docker run --rm --network=none "$image" "$@"; }

echo "==> everything the recipes ask for is installed"
sed -n 's/^        \([^ ]*\) \\$/\1/p' "out/images/$system.Containerfile" | sort > out/images/asked
[ -s out/images/asked ]
# shellcheck disable=SC2046  # one word per package
inside rpm -q --whatprovides $(cat out/images/asked)

echo "==> what it links runs on the oldest processor"
processor="$(sed -n 's/^processor = "\(.*\)"$/\1/p' "recipes/systems/$system.toml")"
mark="$(inside sh -c '
    echo "int main(void) { return 0; }" > /tmp/a.c &&
    gcc -march='"$processor"' /tmp/a.c -o /tmp/a && /tmp/a &&
    readelf -n /tmp/a | sed -n "s/.*x86 ISA needed: //p"')"
echo "$processor asked, the program says: ${mark:-nothing}"
case "$processor:$mark" in
    x86-64-v2:*x86-64-v[34]*)
        echo "this image makes programs that need a newer processor" >&2
        exit 1
        ;;
esac

inside rpm -qa --qf '%{NAME} %{VERSION}-%{RELEASE} %{ARCH}\n' | sort > "out/images/$system.packages"
echo "image: $image ok, $(wc -l < "out/images/$system.packages") packages"
