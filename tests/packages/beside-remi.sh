#!/usr/bin/env bash
# Next to the PHP of Remi, with what the panel installs from there today, and
# next to the PHP of the system. None of the three may notice the others. Then
# the change the servers will go through: ours stays, and the one of Remi goes.
. "$(dirname "$0")/check.sh"

ours="$prefix/bin/php"
digits="${PHP/./}"
theirs="/opt/remi/php$digits/root/usr/bin/php"
system=/usr/bin/php

# From 8.5 on, opcache is PHP itself, there too.
mapfile -t opcache < <(grep -o '^opcache' /contents)
install() { dnf -y --setopt=install_weak_deps=False install "$@"; }
# The network is somebody else's: three tries, and then it is an error, for
# what was not compared is not equal.
retry() {
    local try
    for try in 1 2 3; do
        "$@" && return
        echo "try $try failed"
        sleep $((try * 10))
    done
    return 1
}
remi() {
    install dnf-plugins-core epel-release &&
        dnf config-manager --set-enabled crb &&
        install "https://rpms.remirepo.net/enterprise/remi-release-$(rpm -E '%{rhel}').rpm" &&
        install "php$digits-php-"{fpm,cli,process,mysqlnd,pdo,gd,intl,mbstring,xml,pecl-zip,bcmath,soap,sodium} \
            "${opcache[@]/#/php$digits-php-}"
}
# What a PHP says of itself: version, files, directories and modules.
describe() {
    "$1" -r 'echo PHP_VERSION, "\n", php_ini_loaded_file(), "\n", php_ini_scanned_files(), "\n", ini_get("extension_dir"), "\n";'
    "$1" -m
}
# What changed in the files of the packages that were there before ours.
changed() { xargs rpm -V < /tmp/others 2>&1; }
files_of() { xargs rpm -ql < "$1" | grep '^/' | LC_ALL=C sort -u; }
# The paths a PHP says it uses, that start like this.
mentions() { "$1" -i 2> /dev/null | grep -E "(^|[^[:alnum:]_./])$2"; }

dnf -y -q install findutils diffutils > /dev/null 2>&1
check "the PHP of Remi installs" retry remi
check "the PHP of the system installs" retry install php-cli
[ "$failed" -eq 0 ] || finish
rpm -qa | grep -v '^gpg-pubkey' | LC_ALL=C sort > /tmp/others
changed > /tmp/changed
describe "$theirs" > /tmp/theirs 2>&1
describe "$system" > /tmp/system 2>&1

mapfile -t files < <(delivered)
untouched() {
    check "$1, no file of the others changed" same "$(cat /tmp/changed)" "$(changed)"
    check "$1, the PHP of Remi is the same" same "$(cat /tmp/theirs)" "$(describe "$theirs" 2>&1)"
    check "$1, the PHP of the system is the same" same "$(cat /tmp/system)" "$(describe "$system" 2>&1)"
}

echo "-- side by side"
check "ours installs" install "${files[@]}"
untouched "with ours"
rpm -qa 'xr-*' > /tmp/ours
check "no file is in both" same "" "$(LC_ALL=C comm -12 <(files_of /tmp/ours) <(files_of /tmp/others))"
check "ours starts without a warning" silent "$ours" -v
check "ours does not look at the others" same "" "$(mentions "$ours" '/((etc|var)/)?(opt/remi|php)|/usr/(lib64|share)/php')"
check "Remi does not look at ours" same "" "$(mentions "$theirs" /opt/xrpanel)"
check "sodium uses our library, with another one in the system" used "$ours" sodium

echo "-- what ours does not have"
echo "     Remi: $(head -n 1 /tmp/theirs), ours: $("$ours" -r 'echo PHP_VERSION;')"
"$theirs" /tests/inventory.php > /tmp/inventory-theirs
"$ours" /tests/inventory.php > /tmp/inventory-ours
check "both made a list" [ "$(wc -l < /tmp/inventory-theirs)" -gt 1000 ]
LC_ALL=C comm -23 /tmp/inventory-theirs /tmp/inventory-ours > /tmp/missing
sed 's/^/     missing: /' /tmp/missing
check "nothing is missing but what was accepted" same "" "$(grep -vxFf /tests/remi-accepted.txt /tmp/missing)"
check "the FPM has every module of theirs" same "" \
    "$(LC_ALL=C comm -23 <(modules "${theirs%/bin/php}/sbin/php-fpm" | LC_ALL=C sort) \
        <(modules "$prefix/sbin/php-fpm" | LC_ALL=C sort))"

echo "-- ours goes away"
xargs dnf -y remove < /tmp/ours > /tmp/removal 2>&1 || cat /tmp/removal
check "nothing of ours is left" not test -e /opt/xrpanel
untouched "without ours"

echo "-- the one of Remi goes away"
check "ours installs again" install "${files[@]}"
describe "$ours" > /tmp/before 2>&1
mapfile -t packages < <(rpm -qa "php$digits-*")
check "the one of Remi is removed" dnf -y remove "${packages[@]}"
check "it is gone" not test -e "$theirs"
check "ours is the same" same "$(cat /tmp/before)" "$(describe "$ours" 2>&1)"
# Only now: the server of PostgreSQL has a file that is also of libpq, that comes
# and goes with ours, and its date changes when one of the two leaves.
servers
mapfile -t names < <(cut -d '|' -f 1 /contents)
for name in "${names[@]}"; do
    check "$name still works" used "$ours" "$name"
done
finish
