#!/usr/bin/env bash
# The base package, alone, on the system the servers have.
. "$(dirname "$0")/check.sh"

dnf -y -q install findutils diffutils > /dev/null 2>&1
find / -xdev \( -path /proc -o -path /sys -o -path /var -o -path /tmp -o -path /root \) -prune -o -print |
    sort > /tmp/before
rpm -qa | sort > /tmp/packages-before

file="$(package_file "$package-$PHP.*.rpm")" || exit 1
check "no script of installation" same "" "$(rpm -qp --scripts --triggers "$file")"
check "no unit, and nothing outside its place" same "" \
    "$(rpm -qlp "$file" | grep -Ev '^/opt/xrpanel(/|$)|^/usr/share/licenses/')"
check "it says its API" grep -qE "^$package\(api\) = [0-9]{8}$" <<< "$(rpm -qp --provides "$file")"
check "it offers no library of its own to the system" same "" \
    "$(rpm -qp --provides "$file" | grep '\.so')"

for name in ext-date-lib ext-fileinfo-libmagic ext-mbstring-libmbfl ext-standard-libavifinfo TSRM Zend-asm; do
    check "it has the license of $name" grep -qE "^/usr/share/licenses/[^/]+/$name-LICENSE" \
        <<< "$(rpm -qlp "$file")"
done

check "it installs" dnf -y --setopt=install_weak_deps=False install "$file"
echo "     the system added: $(rpm -qa | sort | comm -13 /tmp/packages-before - |
    grep -v '^xr-' | sed 's/-[^-]*-[^-]*$//' | paste -sd' ' | grep . || echo nothing)"

php="$prefix/bin/php"
fpm="$prefix/sbin/php-fpm"
check "php -v" silent "$php" -v
check "php-fpm -v" silent "$fpm" -v
"$php" -v | head -n 1 | sed 's/^/     /'
version="$(rpm -q --qf '%{VERSION}' "$package")"
check "php is the version of the package" same "$version" "$("$php" -r 'echo PHP_VERSION;')"
check "php-fpm is the version of the package" grep -qF "PHP $version (fpm-fcgi)" <<< "$("$fpm" -v)"
check "the command line has pcntl" has_module "$php" pcntl
check "the FPM does not have pcntl" lacks_module "$fpm" pcntl
# Where there is no package of opcache it is PHP itself, and has to be at work.
if grep -q '^opcache|' /contents; then
    check "opcache is a package of its own" lacks_module "$php" zend_opcache
else
    check "opcache is inside, and works" used "$php" opcache
    check "no .ini turns it on" same "" "$(ls "$prefix/etc/php.d")"
fi
# Old sites, and the files of others, are not all in UTF-8. These are not in the C
# library itself, and nothing says they are missing until a page needs them.
check "it knows the old character sets" silent "$php" /tests/character-sets.php
check "nobody has ffi" lacks_module "$php" ffi
check "php.ini is ours" same "$prefix/etc/php.ini" "$("$php" -r 'echo php_ini_loaded_file();')"
check "enable_dl is off" "$php" -r 'exit((bool) ini_get("enable_dl") ? 1 : 0);'
check "modules are looked for in our directory" same "$prefix/lib/modules" \
    "$("$php" -r 'echo ini_get("extension_dir");')"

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
check "php-fpm -t with a configuration of someone else" "$fpm" -t --fpm-config /tmp/pool.conf
check "it did not make a php for the system" not test -e /usr/bin/php

echo "; changed" >> "$prefix/etc/php.ini"
check "it is removed" rpm -e "$package"
# A php.ini someone changed is kept, under another name: it is not ours.
check "a php.ini that was changed is kept aside" test -f "$prefix/etc/php.ini.rpmsave"
rm "$prefix/etc/php.ini.rpmsave"
left="$(find /opt /usr/share/licenses -path "*xr*" | sort | comm -13 /tmp/before - |
    grep -Ev "^(/opt/xrpanel|/opt/xrpanel/php|$prefix|$prefix/etc)$")"
check "nothing else is left" same "" "$left"
finish
