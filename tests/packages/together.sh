#!/usr/bin/env bash
# All the PHP lines that were made, in one system, as in a server where each
# site chooses its own. PHPS has them: "8.3 8.4 8.5".
read -ra lines <<< "$PHPS"
PHP="${lines[0]}"
. "$(dirname "$0")/check.sh"
. "$(dirname "$0")/site.sh"

# From here on, what check.sh and site.sh do is about this line.
use() {
    prefix="/opt/xrpanel/php/${1/./}"
    package="xr-php${1/./}"
    php="$prefix/bin/php"
    fpm="$prefix/sbin/php-fpm"
    name="$1"
}
describe() { "$php" -r 'echo PHP_VERSION, " ", php_ini_loaded_file(), " ", ini_get("extension_dir"), "\n";' && "$php" -m; }
works() { used "$php" "$1"; }
# The answer of a page of the FPM of a line.
answer() { ask gateway "$1" fast.php 2>&1; }
installed_version() { rpm -q --qf '%{VERSION}' "$package"; }

if [ "${#lines[@]}" -lt 2 ]; then
    echo "FAIL there is only PHP $PHPS: two are needed"
    exit 1
fi
make_site

echo "-- one at a time"
for line in "${lines[@]}"; do
    use "$line"
    mapfile -t files < <(delivered)
    check "PHP $line installs next to the ones before" dnf -y --setopt=install_weak_deps=False install "${files[@]}"
    describe > "/tmp/alone-$line" 2>&1
done
check "one copy of each of our libraries" same "" "$(rpm -qa --qf '%{NAME}\n' 'xr-lib-*' | sort | uniq -d)"

echo "-- all of them"
for line in "${lines[@]}"; do
    use "$line"
    check "PHP $line is what it was before the others" same "$(cat "/tmp/alone-$line")" "$(describe 2>&1)"
    check "PHP $line uses the library of cryptography" works sodium
    check "PHP $line uses the library of images" works gd
    { global && pool "$line"; } > "/etc/site-$line.conf"
    start_fpm "$line"
done
for line in "${lines[@]}"; do
    use "$line"
    check "the FPM of $line answers, with the others up" same "$(installed_version)" "$(answer "$line")"
done

gone="${lines[0]}"
echo "-- $gone goes away"
use "$gone"
kill "$(master)"
mapfile -t packages < <(rpm -qa "$package-*" "$package")
check "it is removed" dnf -y remove "${packages[@]}"
check "nothing of it is left" not test -e "$prefix"
for line in "${lines[@]:1}"; do
    use "$line"
    check "PHP $line is the same" same "$(cat "/tmp/alone-$line")" "$(describe 2>&1)"
    check "its libraries are there" works gd
    check "its FPM goes on" same "$(installed_version)" "$(answer "$line")"
done
if [ "$failed" -ne 0 ]; then
    tail -n 40 "$run"/*.log "$run/output"
fi
for line in "${lines[@]:1}"; do
    use "$line"
    kill "$(master)"
done
wait
finish
