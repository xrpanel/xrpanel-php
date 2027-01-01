#!/usr/bin/env bash
# Each extension package alone, on the system the servers have; then all of
# them together. What is inside each one comes from the recipes, in /contents.
. "$(dirname "$0")/check.sh"

php="$prefix/bin/php"
fpm="$prefix/sbin/php-fpm"
install() { dnf -y --setopt=install_weak_deps=False install "$@"; }
words() { tr ' ' '\n' <<< "$1" | grep . | LC_ALL=C sort; }
installed() { rpm -qa | LC_ALL=C sort; }
# The modules a program has now, and did not have with the base alone.
added() { modules "$1" | LC_ALL=C sort | LC_ALL=C comm -13 "$2" -; }
# The options are only for opcache, which is off on the command line: the
# others do not know them.
works() { used "$php" "$1"; }
file_of() { package_file "$package-$1-$(column 6 "$1")-*.rpm"; }
library_file() { package_file "$1-[0-9]*.rpm"; }
# The names, the files or whatever is in a column of the extensions given.
column() {
    local number="$1" name
    shift
    for name in "$@"; do
        grep "^$name|" /contents | cut -d '|' -f "$number"
    done | paste -sd ' '
}
# The packages of our libraries, once each.
libraries_of() { column 5 "$@" | tr ' ' '\n' | grep . | LC_ALL=C sort -u; }

# What it asks of PHP. One that comes with PHP is of the same build. One with a
# version of its own only needs a PHP it can talk to.
asks() {
    local version
    version="$(rpm -q --qf '%{VERSION}' "$package")"
    if [ "$(column 6 "$1")" = "$version" ]; then
        echo "$package = $version-$(rpm -q --qf '%{RELEASE}' "$package")"
    else
        rpm -q --provides "$package" | grep -F "$package(api) = "
    fi
}
# The files of a package, without the text of its license.
files_of() { rpm -qlp "$1" | grep -v '^/usr/share/licenses/' | LC_ALL=C sort; }

dnf -y -q install findutils > /dev/null 2>&1
servers

base="$(package_file "$package-$PHP.*.rpm")" || exit 1
check "the base installs" install "$base"
modules "$php" | LC_ALL=C sort > /tmp/cli
modules "$fpm" | LC_ALL=C sort > /tmp/fpm
installed > /tmp/installed
mapfile -t names < <(cut -d '|' -f 1 /contents)
[ "${#names[@]}" -gt 0 ] || { echo "FAIL /contents says nothing"; exit 1; }

for name in "${names[@]}"; do
    echo "-- $package-$name"
    read -ra needs <<< "$(column 2 "$name")"
    together=("$name" "${needs[@]}")
    files=()
    for each in "${together[@]}"; do
        file="$(file_of "$each")" || exit 1
        files+=("$file")
    done
    mapfile -t libraries < <(libraries_of "${together[@]}")
    for library in "${libraries[@]}"; do
        file="$(library_file "$library")" || exit 1
        files+=("$file")
    done
    expected="$(words "$(column 3 "${together[@]}")")"
    check "no script of installation" same "" "$(rpm -qp --scripts --triggers "${files[0]}")"
    check "the files are the ones of its modules" same "$(words "$(column 4 "$name")")" \
        "$(files_of "${files[0]}")"
    check "it asks for the PHP it was made for" grep -qxF "$(asks "$name")" \
        <<< "$(rpm -qp --requires "${files[0]}")"
    check "it installs" install "${files[@]}"
    echo "     the system added: $(installed | LC_ALL=C comm -13 /tmp/installed - |
        grep -v '^xr-' | sed 's/-[^-]*-[^-]*$//' | paste -sd' ' | grep . || echo nothing)"
    check "php starts without a warning" silent "$php" -v
    check "the command line has its modules, and no other" same "$expected" "$(added "$php" /tmp/cli)"
    check "the FPM too" same "$expected" "$(added "$fpm" /tmp/fpm)"
    check "it works" works "$name"
    check "it is removed" dnf -y remove "${together[@]/#/$package-}" "${libraries[@]}"
    check "removing turned it off" same "" "$(added "$php" /tmp/cli)"
    check "nothing of it is left" same "" \
        "$(installed | LC_ALL=C comm -13 /tmp/installed -; find "$prefix/etc/php.d" "$prefix/lib/modules" -type f)"
done

echo "-- all together"
files=()
for name in "${names[@]}"; do
    file="$(file_of "$name")" || exit 1
    files+=("$file")
done
mapfile -t libraries < <(libraries_of "${names[@]}")
for library in "${libraries[@]}"; do
    file="$(library_file "$library")" || exit 1
    files+=("$file")
done
check "they install" install "${files[@]}"
expected="$(words "$(column 3 "${names[@]}")")"
check "php starts without a warning" silent "$php" -v
check "the FPM starts without a warning" silent "$fpm" -v
check "the command line has them all" same "$expected" "$(added "$php" /tmp/cli)"
check "the FPM has them all" same "$expected" "$(added "$fpm" /tmp/fpm)"
for name in "${names[@]}"; do
    check "$name works among the others" works "$name"
done
# With the loader of ionCube there is no compiler to machine code. Most servers
# do not have it, so the others work together once more, without it.
if [ -e "$prefix/etc/php.d/05-ioncube.ini" ]; then
    check "the loader of ionCube leaves alone" rpm -e "$package-ioncube"
    mapfile -t names < <(printf '%s\n' "${names[@]}" | grep -vx ioncube)
    for name in "${names[@]}"; do
        check "$name works among the others, compiled" works "$name"
    done
fi

echo "; changed" >> "$prefix/etc/php.d/20-gd.ini"
check "all are removed" rpm -e "$package" "${names[@]/#/$package-}" "${libraries[@]}"
check "a file someone changed is kept aside, where PHP does not read it" same \
    "$prefix/etc/php.d/20-gd.ini.rpmsave" "$(find "${prefix%/*}" -type f)"
finish
