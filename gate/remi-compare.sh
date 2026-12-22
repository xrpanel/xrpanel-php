#!/usr/bin/env bash
# Item 7: installs what the panel installs from Remi today, then our packages
# next to it, and compares what each PHP offers. Only the result of the public
# packages is looked at; nothing of theirs is used here.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

report=/out/report/70-remi.md
mkdir -p /out/report /out/log
script_tools
el="$(rpm -E '%{rhel}')"
theirs="php$PHP_VV-php"
their_root="/opt/remi/php$PHP_VV/root/usr"
verify_theirs() { rpm -qa "php$PHP_VV*" | sort | xargs rpm -V 2>&1 || true; }

{
    dnf -y install dnf-plugins-core epel-release
    dnf config-manager --set-enabled crb
    dnf -y install "https://rpms.remirepo.net/enterprise/remi-release-$el.rpm"
    dnf -y install "$theirs"-{fpm,cli,process,opcache,mysqlnd,pdo,gd,intl,mbstring,xml,pecl-zip,bcmath,soap,sodium}
} > /out/log/remi-install.log 2>&1 || {
    tail -30 /out/log/remi-install.log
    exit 1
}
their_modules="$("$their_root/sbin/php-fpm" -m 2> /dev/null)"
"$their_root/bin/php" inventory.php > /out/log/inventory-remi.txt
verify_theirs > /tmp/verify-before

dnf -y --setopt=install_weak_deps=False install /out/rpm-r1/*.rpm > /out/log/remi-ours.log 2>&1
"$PREFIX/bin/php" inventory.php > /out/log/inventory-ours.txt
verify_theirs > /tmp/verify-after

comm -23 /out/log/inventory-remi.txt /out/log/inventory-ours.txt > /out/log/only-remi.txt
comm -13 /out/log/inventory-remi.txt /out/log/inventory-ours.txt > /out/log/only-ours.txt
fpm_only() { sort -fu <(echo "$1") | grep -Ev '^\[|^$'; }

{
    echo "## 7. What each PHP offers"
    echo
    echo "Theirs: $("$their_root/bin/php" -v 2> /dev/null | head -1)"
    echo
    echo "Ours: $("$PREFIX/bin/php" -v 2> /dev/null | head -1)"
    echo
    echo "| | Only Remi | Only ours |"
    echo "| --- | --- | --- |"
    for kind in extension "zend extension" function class constant setting "password algorithm" "hash algorithm" \
        "stream wrapper" "stream transport" "stream filter" gd "curl protocol" "pdo driver"; do
        echo "| $kind | $(grep -c "^$kind " /out/log/only-remi.txt || true) | $(grep -c "^$kind " /out/log/only-ours.txt || true) |"
    done
    echo
    echo "FPM modules only in Remi: $(comm -23 <(fpm_only "$their_modules") <(fpm_only "$("$PREFIX/sbin/php-fpm" -m 2> /dev/null)") | paste -sd' ' | grep . || echo none)"
    echo
    echo "FPM modules only in ours: $(comm -13 <(fpm_only "$their_modules") <(fpm_only "$("$PREFIX/sbin/php-fpm" -m 2> /dev/null)") | paste -sd' ' | grep . || echo none)"
    echo
    echo "Our packages changed a file of theirs: $(if cmp -s /tmp/verify-before /tmp/verify-after; then echo no; else echo '**YES**'; fi)"
    echo
    echo "Only in Remi (first 150 lines, the full list is in \`only-remi.txt\`):"
    echo
    echo '```'
    head -150 /out/log/only-remi.txt
    echo '```'
    echo
    echo "Only in ours (first 40 lines):"
    echo
    echo '```'
    head -40 /out/log/only-ours.txt
    echo '```'
    echo
} > "$report"
