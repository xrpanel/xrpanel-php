#!/usr/bin/env bash
# The package to compile extensions: it compiles one, and PHP loads it.
. "$(dirname "$0")/check.sh"

base="$(package_file "$package-$PHP.*.rpm")" || exit 1
devel="$(package_file "$package-devel-$PHP.*.rpm")" || exit 1
check "it installs, without network" rpm -i "$base" "$devel"

cp -R /tests/sample /tmp/sample
cd /tmp/sample || exit 1
compile() {
    "$prefix/bin/phpize" && ./configure --with-php-config="$prefix/bin/php-config" &&
        make && make install
}
check "phpize, configure and make" compile
check "it is installed in our directory" test -f "$prefix/lib/modules/sample.so"
answer="$("$prefix/bin/php" -d extension=sample -r 'echo sample_double(21);' 2>&1)"
check "PHP loads it" same 42 "$answer"
finish
