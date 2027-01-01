# shellcheck shell=bash
# shellcheck disable=SC2034  # read by the scripts that source this file
# What the tests of the packages have in common. Each check is one line, and
# all of them run: the script ends with an error if any failed.
set -uo pipefail

prefix="/opt/xrpanel/php/${PHP/./}"
package="xr-php${PHP/./}"
failed=0

# check NAME COMMAND...
check() {
    local name="$1" output
    shift
    if output="$("$@" 2>&1)"; then
        echo "ok   $name"
    else
        echo "FAIL $name"
        echo "$output" | head -n 20 | sed 's/^/     /'
        failed=1
    fi
}

finish() {
    if [ "$failed" -ne 0 ]; then
        echo "FAILED"
        exit 1
    fi
}

not() { ! "$@"; }
same() { [ "$1" = "$2" ] || { echo "expected: $1"; echo "found:    $2"; return 1; }; }
# Nothing in the error output: PHP starts with a warning, and an answer of
# success, when a module does not load.
silent() {
    local errors code=0
    errors="$("$@" 2>&1 > /dev/null)" || code=$?
    echo "$errors"
    [ "$code" -eq 0 ] && [ -z "$errors" ]
}
# The modules a program shows, once each, in small letters and with _ for a
# space. A Zend extension is in two lists.
modules() { "$1" -m 2> /dev/null | grep -Ev '^(\[|$)' | tr '[:upper:] ' '[:lower:]_' | sort -u; }
has_module() { grep -qx "$2" <<< "$(modules "$1")"; }
# "It is not there" is only an answer when there is a list to look at.
lacks_module() { has_module "$1" core && ! has_module "$1" "$2"; }

# The servers the tests of memcached, pgsql and redis talk to. AlmaLinux 9 has
# Redis, and 10 Valkey. The ones of MongoDB and LDAP are in none of them.
servers() {
    dnf -y -q install memcached postgresql-server > /dev/null 2>&1
    dnf -y -q install redis > /dev/null 2>&1 || dnf -y -q install valkey > /dev/null 2>&1
    # And a font, for imagick to write with.
    dnf -y -q install dejavu-sans-fonts > /dev/null 2>&1
}

# used PHP NAME: a program that uses an extension, and says nothing if it is
# good. The compiler of opcache is off in PHP, and up to 8.3 without memory too.
# It does not work while xdebug watches, so that one waits for its own test; and
# with the loader of ionCube it never does, and PHP would complain.
used() {
    local jit=tracing
    [ ! -e "${1%/bin/php}/etc/php.d/05-ioncube.ini" ] || jit=disable
    silent "$1" -d opcache.enable_cli=1 -d opcache.jit="$jit" -d opcache.jit_buffer_size=16M -d xdebug.mode=off \
        "/tests/extensions/$2.php"
}

# What a server gets of this PHP line: its packages and our libraries, without
# what is for compiling. The packages of other lines may be there too.
delivered() {
    find /packages/ \( -name "$package-*.rpm" -o -name 'xr-lib-*.rpm' \) ! -name '*-devel-*'
}

# Only what comes in the source of PHP: the others have a version of their own.
delivered_with_php() {
    local others
    others="$(awk -F '|' -v php="$PHP" 'index($6, php ".") != 1 { print $1 }' /contents | sed "s#.*#/$package-&-[0-9]#")"
    if [ -z "$others" ]; then delivered; else delivered | grep -v "$others"; fi
}

# The file of a package. Without it there is nothing to test, and every "it
# does not have this" would pass.
package_file() {
    local found
    found="$(find /packages/ -name "$1")"
    if [ -z "$found" ] || [ ! -f "$found" ]; then
        echo "FAIL expected one package $1, found: ${found:-none}" >&2
        exit 1
    fi
    echo "$found"
}
