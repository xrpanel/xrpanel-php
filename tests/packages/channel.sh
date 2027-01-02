#!/usr/bin/env bash
# What a server does with the packages it downloaded: installs them, when they are
# signed by the key it knows, and uses them. Every PHP line of the channel is here,
# with every extension that is for a server.
PHP=8.4
. "$(dirname "$0")/check.sh"

dnf -y -q install findutils > /dev/null 2>&1
mapfile -t files < <(find /packages/ -name '*.rpm' ! -name '*-devel-*' ! -name '*-xdebug-*' | LC_ALL=C sort)
mapfile -t phps < <(find /packages/ -name 'xr-php*-devel-*.rpm' | sed -n -E 's#^.*/xr-php([0-9])([0-9]+)-devel-.*#\1.\2#p' | sort -uV)
install() { dnf -y --setopt=install_weak_deps=False --setopt=localpkg_gpgcheck=1 install "$@"; }

check "there are packages, of ${phps[*]}" [ "${#phps[@]}" -gt 0 ]
check "without the key, nothing is installed" not install "${files[@]}"
rpm --import /public.asc
check "with the key, all of them are" install "${files[@]}"
for php in "${phps[@]}"; do
    at="/opt/xrpanel/php/${php/./}"
    check "$php starts without a word" silent "$at/bin/php" -v
    check "$php: so does its FPM" silent "$at/sbin/php-fpm" -m
done
finish
