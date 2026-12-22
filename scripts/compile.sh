#!/usr/bin/env bash
# Runs inside the build image, without network: scripts/build-packages.sh
# starts it. Makes the packages of the libraries, one after the other, each one
# installed for the next ones, and then the packages of PHP.
#
#   /work      the specs, the list of libraries and the checked source
#   /packages  where the packages go
set -euo pipefail

package() {
    echo "==> $1"
    rpmbuild -bb --target x86_64 \
        --define '_topdir /build' --define '_sourcedir /work/sources' \
        --define '_rpmdir /packages' \
        --define '_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm' \
        "/work/$1.spec"
}

while IFS= read -r library; do
    package "$library"
    # What was just made, and not what someone left in the directory.
    mapfile -t files < <(rpmspec -q --target x86_64 \
        --qf '/packages/%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm\n' "/work/$library.spec")
    rpm -i "${files[@]}"
done < /work/libraries
package php
