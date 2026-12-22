#!/usr/bin/env bash
# Installs one set of packages in a clean container, without CRB or EPEL, and
# looks at what it got. Prints markdown to /out/report.
#   install-check.sh rpm-r1|nfpm
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

set_name="$1"
report="/out/report/20-install-$set_name.md"
mkdir -p /out/report /out/log
script_tools
find /opt | sort > /tmp/before
rpm -qa --qf '%{NAME}\n' | sort -u > /tmp/packages

dnf -y --setopt=install_weak_deps=False install "/out/$set_name"/*.rpm > "/out/log/install-$set_name.log" 2>&1 || {
    tail -30 "/out/log/install-$set_name.log"
    exit 1
}

result() { if "$@" > /tmp/result 2>&1; then echo ok; else echo "**FAILED** $(head -c 300 /tmp/result | tr '\n|' '  ')"; fi; }
modules() { "$1" -m 2> /dev/null | sed -n '/^\[PHP Modules\]/,/^\[Zend/p' | grep -Ev '^\[|^$' | sort -f; }
lacks() { ! grep -qix "$2" <<< "$(modules "$1")"; }
quiet() { [ -z "$("$@" 2>&1 > /dev/null)" ]; }

cat > /tmp/pool.conf << 'EOF'
[global]
error_log = /tmp/fpm.log
[check]
listen = /tmp/check.sock
user = nobody
group = nobody
pm = ondemand
pm.max_children = 2
EOF

{
    echo "### Clean install from \`$set_name\`"
    echo
    echo "Packages the system had to add:"
    echo
    echo '```'
    rpm -qa --qf '%{NAME}\n' | sort -u | comm -13 /tmp/packages - | grep -v '^xr-' | paste -sd' '
    echo '```'
    echo
    echo "| Check | Result |"
    echo "| --- | --- |"
    echo "| \`php -v\` | $("$PREFIX/bin/php" -v 2>&1 | head -1) |"
    echo "| \`php-fpm -v\` | $("$PREFIX/sbin/php-fpm" -v 2>&1 | head -1) |"
    echo "| The command line loads every module without a warning | $(result quiet "$PREFIX/bin/php" -v) |"
    echo "| The FPM loads every module without a warning | $(result quiet "$PREFIX/sbin/php-fpm" -v) |"
    echo "| \`php-fpm -t --fpm-config\` | $(result "$PREFIX/sbin/php-fpm" -t --fpm-config /tmp/pool.conf) |"
    echo "| \`pcntl\` is missing from the FPM | $(result lacks "$PREFIX/sbin/php-fpm" pcntl) |"
    echo "| \`ffi\` is missing from the command line | $(result lacks "$PREFIX/bin/php" ffi) |"
    echo "| \`enable_dl\` is off | $(result "$PREFIX/bin/php" -r 'exit(ini_get("enable_dl") ? 1 : 0);') |"
    echo "| Every shared library is found | $(result bash -c "! find $PREFIX $LIBROOT -name '*.so*' -o -type f -perm -u+x | xargs ldd 2>/dev/null | grep 'not found'") |"
    echo "| An extension cannot be installed without its PHP | $(result bash -c "! rpm -e --test $PKG") |"
    echo
    echo "Command line modules: $(modules "$PREFIX/bin/php" | paste -sd' ')"
    echo
    echo "FPM modules: $(modules "$PREFIX/sbin/php-fpm" | paste -sd' ')"
    echo
} > "$report"

rpm -qa 'xr-*' | xargs rpm -e
{
    left="$(find /opt | sort | comm -13 /tmp/before - | paste -sd' ')"
    echo "Left in \`/opt\` after removing the packages: ${left:-nothing}"
    echo
} >> "$report"

if grep -q 'FAILED' "$report"; then exit 1; fi
