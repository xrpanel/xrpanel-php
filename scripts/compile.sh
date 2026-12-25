#!/usr/bin/env bash
# Runs inside the build image, without network: scripts/build-libraries.sh and
# scripts/build-packages.sh start it.
#
#   compile.sh libraries   makes the packages of our libraries, one after the
#                          other, each one installed for the next ones
#   compile.sh php         makes the packages of PHP, with those libraries,
#                          already made
#
#   /work      the specs, the list of libraries and the checked source
#   /packages  where the packages are
set -euo pipefail

package() {
    echo "==> $1"
    rpmbuild -bb --target x86_64 \
        --define '_topdir /build' --define '_sourcedir /work/sources' \
        --define '_rpmdir /packages' \
        --define '_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm' \
        "/work/$1.spec"
}

# Installs the packages of a library that its recipe makes: the ones of another
# version may be in the directory too.
use() {
    local files
    mapfile -t files < <(rpmspec -q --target x86_64 \
        --qf '/packages/%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm\n' "/work/$1.spec")
    rpm -i "${files[@]}"
}

while IFS= read -r library; do
    [ "$1" = php ] || package "$library"
    use "$library"
done < /work/libraries
[ "$1" = libraries ] || package php
