#!/usr/bin/env bash
# Item 4: the labels the policy of the system gives to our paths. It reads the
# policy files; SELinux itself does not have to be on, and is not in a container.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

report=/out/report/40-selinux.md
mkdir -p /out/report
dnf -y -q install selinux-policy-targeted libselinux-utils > /out/log/selinux.log 2>&1
contexts=/etc/selinux/targeted/contexts/files/file_contexts

label() { matchpathcon -n -f "$contexts" "$1" 2>&1 | head -1; }

{
    echo "## 4. SELinux labels"
    echo
    echo "Policy: $(rpm -q selinux-policy-targeted). Not measured: the FPM running in enforcing mode."
    echo
    echo "| Path | Label |"
    echo "| --- | --- |"
    for path in \
        "$PREFIX/sbin/php-fpm" "$PREFIX/bin/php" "$PREFIX/lib/modules/gd.so" \
        "$PREFIX/etc/php.ini" "$PREFIX/etc/php.d/20-gd.ini" \
        "$LIBROOT/libsodium.so.26" \
        /usr/sbin/php-fpm /opt/remi/php84/root/usr/sbin/php-fpm; do
        echo "| \`$path\` | \`$(label "$path")\` |"
    done
    echo
} > "$report"
