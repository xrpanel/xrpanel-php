#!/usr/bin/env bash
# Packs the staged tree with rpmbuild, from a generated spec.
#   package-rpm.sh RELEASE
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

release="$1"
top="$WORK/rpmbuild-$release"
mkdir -p "$top" "/out/rpm-r$release"
spec="$top/$PKG.spec"

# A configuration file the administrator changed is never overwritten.
files() { sed -E "s#^($PREFIX/etc/.*)#%config(noreplace) \1#" "$1"; }

directories() { (cd "$STAGE" && find "$@" -type d | sed 's/^\./%dir /' | sort); }

other_packages() { (cd "$LISTS" && find . -type f ! -name base | sed 's/^\.\///' | sort); }

declare_package() {
    local name="$1" needs
    if [ "$name" = libsodium ]; then
        echo "%package -n xr-lib-libsodium"
        echo "Version: $SODIUM_VERSION"
        echo "Summary: libsodium for the PHP packages"
        echo "License: ISC"
        echo "%description -n xr-lib-libsodium"
        echo "libsodium $SODIUM_VERSION, private to the PHP packages."
        echo
        return
    fi
    echo "%package $name"
    echo "Summary: The $name package of PHP $PHP_VERSION"
    echo "Requires: $PKG = $PHP_VERSION-$release.el$EL"
    if [ -f "$WORK/needs-$name" ]; then
        needs="$(cat "$WORK/needs-$name")"
        if [ "$needs" != - ]; then echo "Requires: $PKG-$needs = $PHP_VERSION-$release.el$EL"; fi
    fi
    if [ "$name" = sodium ] && [ -f "$LISTS/libsodium" ]; then
        echo "Requires: xr-lib-libsodium >= $SODIUM_VERSION"
    fi
    echo "%description $name"
    echo "The $name package of PHP $PHP_VERSION."
    echo
}

declare_files() {
    local name="$1"
    if [ "$name" = libsodium ]; then
        echo "%files -n xr-lib-libsodium"
        echo "%dir /opt/xrpanel"
        echo "%dir /opt/xrpanel/php"
        echo "%dir $LIBROOT"
    else
        echo "%files $name"
    fi
    if [ "$name" = devel ]; then directories ".$PREFIX/include" ".$PREFIX/lib/php/build"; fi
    files "$LISTS/$name"
    echo
}

{
    # The tree is already stripped, and rpm must not touch the files again.
    # What no package takes is not an error: it was left out on purpose.
    cat << EOF
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global _unpackaged_files_terminate_build 0
%global __provides_exclude_from ^/opt/xrpanel/.*\$
%global __requires_exclude ^libsodium\\\\.so.*\$

Name: $PKG
Version: $PHP_VERSION
Release: $release.el$EL
Summary: PHP $PHP_VERSION, installed next to the PHP of the system
License: PHP-3.01
URL: https://www.php.net/
Provides: $PKG(api) = $API

%description
The command line, the FPM and the core of PHP $PHP_VERSION, under $PREFIX.

EOF
    for name in $(other_packages); do declare_package "$name"; done
    echo "%install"
    echo "mkdir -p %{buildroot}"
    echo "cp -a $STAGE/. %{buildroot}/"
    echo
    echo "%files"
    echo "%dir /opt/xrpanel"
    echo "%dir /opt/xrpanel/php"
    directories ".$PREFIX" | grep -Ev "$PREFIX/(include|lib/php/build)"
    files "$LISTS/base"
    echo
    for name in $(other_packages); do declare_files "$name"; done
} > "$spec"
cp "$spec" "$LOG/"

# On the v2 variant of AlmaLinux 10 the default is x86_64_v2, which the
# ordinary system does not install.
rpmbuild -bb --target x86_64 --define "_topdir $top" "$spec" > "$LOG/rpmbuild-$release.log" 2>&1 || {
    tail -30 "$LOG/rpmbuild-$release.log"
    exit 1
}
find "$top/RPMS" -name '*.rpm' -exec cp {} "/out/rpm-r$release/" \;
