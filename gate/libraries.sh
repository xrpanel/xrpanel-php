#!/usr/bin/env bash
# Item 3: where each library comes from. CRB is for building only: servers do
# not have it on, so a runtime library that lives only there counts as missing.
set -Eeuo pipefail

report=/out/report/30-libraries.md
mkdir -p /out/report
dnf -y -q install dnf-plugins-core
dnf config-manager --set-enabled crb

# where PACKAGE: "repository version" of the newest one, or "missing"
where() {
    local found
    found="$(dnf -q repoquery --latest-limit=1 --arch=x86_64 --qf '%{repoid} %{version}\n' "$1" 2> /dev/null | grep . | head -1 || true)"
    case "$found" in
        '') echo "**missing**" ;;
        crb*) echo "**build only** ($found)" ;;
        *) echo "$found" ;;
    esac
}
headers() {
    if [ "$1" = - ]; then echo "-"; else where "$1" | tr -d '*'; fi
}

{
    echo "## 3. Libraries in the base system"
    echo
    echo "| For | Library | On a server | To build |"
    echo "| --- | --- | --- | --- |"
    while read -r use library devel; do
        echo "| $use | $library | $(where "$library") | $(headers "$devel") |"
    done << 'EOF'
sodium libsodium libsodium-devel
mbstring oniguruma oniguruma-devel
zip libzip libzip-devel
gd libwebp libwebp-devel
gd libXpm libXpm-devel
gd libavif libavif-devel
password_hash libargon2 libargon2-devel
xsl libxslt libxslt-devel
curl libcurl libcurl-devel
pgsql libpq libpq-devel
ldap openldap openldap-devel
gmp gmp gmp-devel
tidy libtidy libtidy-devel
imagick ImageMagick-libs ImageMagick-devel
memcached libmemcached-awesome libmemcached-awesome-devel
memcached libmemcached libmemcached-devel
memcached libmemcached-libs libmemcached-devel
redis lz4-libs lz4-devel
redis libzstd libzstd-devel
redis liblzf liblzf-devel
mongodb snappy snappy-devel
mongodb cyrus-sasl-lib cyrus-sasl-devel
mongodb utf8proc utf8proc-devel
mongodb libbson libbson-devel
imap uw-imap uw-imap-devel
imap libc-client libc-client-devel
enchant enchant2 enchant2-devel
snmp net-snmp-libs net-snmp-devel
EOF
    echo
} > "$report"
