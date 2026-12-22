# shellcheck shell=bash
# shellcheck disable=SC2034  # read by the scripts that source this file
# What the gate builds. Every download is pinned by its SHA-256.

PHP_VERSION=8.4.29
PHP_VV=84
PHP_SHA256=f9b561a9990affaf48d0bec376a6b8c15c3324db0eac178b2a90a31bd285db47

SODIUM_VERSION=1.0.22
SODIUM_SHA256=adbdd8f16149e81ac6078a03aca6fc03b592b89ef7b5ed83841c086191be3349

NFPM_VERSION=2.49.2
NFPM_SHA256=494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15

PKG="xr-php$PHP_VV"
PREFIX="/opt/xrpanel/php/$PHP_VV"
LIBROOT=/opt/xrpanel/php/lib

# The processor every package must run on (docs/gate.md, item 5).
MARCH=x86-64-v2

# One line per extension package: name, ini priority:module..., and the other
# extension package it needs ("-" for none). "zend:" marks a Zend extension.
EXTENSIONS="\
opcache 10:zend:opcache -
mysqlnd 20:mysqlnd 30:mysqli 30:pdo_mysql pdo
pdo 20:pdo 20:sqlite3 30:pdo_sqlite -
gd 20:gd -
intl 20:intl -
mbstring 20:mbstring -
xml 20:dom 20:simplexml 20:xml 20:xmlwriter 30:xmlreader 30:xsl -
zip 20:zip -
bcmath 20:bcmath -
soap 20:soap -
sodium 20:sodium -"

# --- helpers -----------------------------------------------------------------

say() { printf '\n==> %s\n' "$*"; }

# fetch URL SHA256 FILE: a file that does not match never reaches the build.
fetch() {
    curl -fsSL --retry 3 --retry-delay 5 -o "$3" "$1"
    if ! echo "$2  $3" | sha256sum -c --status; then
        echo "SHA-256 mismatch for $1: got $(sha256sum "$3" | cut -d' ' -f1)" >&2
        mv "$3" "$3.refused"
        return 1
    fi
}

# The base image is minimal: what the scripts themselves use is installed
# first, so it does not show up as something the packages asked for.
script_tools() { dnf -y -q install findutils gawk diffutils > /dev/null; }

# timed LABEL COMMAND...: appends a table row to $TIMES.
timed() {
    local label="$1" start=$SECONDS
    shift
    "$@"
    echo "| $label | $((SECONDS - start)) s |" >> "$TIMES"
}

# mib BYTES
mib() { awk -v b="$1" 'BEGIN { printf "%.2f MiB", b / 1048576 }'; }
