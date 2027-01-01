#!/usr/bin/env bash
# Runs inside the build image, without network: scripts/build-libraries.sh and
# scripts/build-packages.sh start it.
#
#   compile.sh libraries   makes the packages of our libraries, one after the
#                          other, each one installed for the next ones
#   compile.sh php         makes the packages of PHP, with those libraries,
#                          already made, and then the ones of the extensions
#                          that do not come with PHP
#
#   /work      the specs, the lists of what to make and the checked source
#   /packages  where the packages are
set -euo pipefail

package() {
    echo "==> $1"
    rpmbuild -bb --target x86_64 \
        --define '_topdir /build' --define '_sourcedir /work/sources' \
        --define '_rpmdir /packages' \
        --define '_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm' \
        "/work/$1.spec" < /dev/null
}

# The packages a spec makes: the ones of another version may be in the
# directory too.
made() {
    rpmspec -q --target x86_64 --qf "$2" "/work/$1.spec"
}
use() {
    local files
    mapfile -t files < <(made "$1" '/packages/%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm\n')
    rpm -i "${files[@]}"
}

while IFS= read -r library; do
    [ "$1" = php ] || package "$library"
    use "$library"
done < /work/libraries
[ "$1" = php ] || exit 0
package php

# PHP as it is delivered, with nothing but the base, and what is for compiling.
[ -s /work/outside ] || exit 0
mapfile -t files < <(made php '/packages/%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm\n' | head -n 2)
rpm -i "${files[@]}"
while read -r name uses; do
    # Some of them look around for others and use what they find: each one is
    # compiled only with the ones its recipe says.
    for used in $uses; do
        use "outside-$used"
    done
    package "outside-$name"
    for used in $uses; do
        mapfile -t files < <(made "outside-$used" '%{NAME}\n')
        rpm -e "${files[@]}"
    done
done < /work/outside
