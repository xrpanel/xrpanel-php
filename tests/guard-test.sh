#!/usr/bin/env bash
# The guard has to catch each thing it promises to catch, and nothing else.
# Every sample is assembled at run time, so this file passes the guard.
set -u

guard="$(cd "$(dirname "$0")/.." && pwd)/scripts/guard.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0
unset CI

fresh() {
    rm -rf "$work/repo"
    mkdir -p "$work/repo"
    git -C "$work/repo" init -q
}

# expect refuse|accept NAME LINE
expect() {
    fresh
    printf '%s\n' "$3" > "$work/repo/sample.txt"
    check "$1" "$2"
}

check() {
    if bash "$guard" "$work/repo" >"$work/log" 2>&1; then got=accept; else got=refuse; fi
    if [ "$got" = "$1" ]; then
        echo "ok   $2"
    else
        echo "FAIL $2: expected $1, got $got"
        sed 's/^/     /' "$work/log"
        failed=1
    fi
}

dashes='-----'
expect refuse "a PEM private key" "${dashes}BEGIN PRIVATE KEY${dashes}"
expect refuse "an RSA private key" "${dashes}BEGIN RSA PRIVATE KEY${dashes}"
expect refuse "an OpenSSH private key" "${dashes}BEGIN OPENSSH PRIVATE KEY${dashes}"
expect refuse "an OpenPGP private key" "${dashes}BEGIN PGP PRIVATE KEY BLOCK${dashes}"
begins="MFECAQEwBQYD""K2Vw"
expect refuse "the file of a key of the index" "pkcs""8=${begins}BCIEIAAAAAAAAAAAAAAAAAAA"
expect refuse "what is inside it" "key: ${begins}BCIE"
expect refuse "the same, as other programs write it" "MC4CAQAwBQYD""K2VwBCIEIAAA"
expect accept "a public key of the index" "php-stable-2027 AAAAC3NzaC1lZDI1NTE5AAAAIAAAAAAAAAAAAAAAAAA="
expect accept "a public key" "${dashes}BEGIN PUBLIC KEY${dashes}"
expect refuse "a public address" "host = 8.8.""4.4"
expect refuse "a private network address" "host=10.0.""3.7:22"
expect refuse "an address at the start of the line" "10.0.""3.7 host"
expect refuse "an address next to loopback" "127.0.0.1 10.0.""3.7"
expect accept "loopback" "listen 127.0.0.1:8080"
expect accept "a documentation address" "ping 192.0.2.15"
expect accept "a version number" "php 8.4.29 and 7.1.1-47"
expect accept "a marked line" "host = 8.8.""4.4 # guard:allow"

fresh
printf '# comment\n\nserver-of-mine\n' > "$work/repo/.private-names"
echo ".private-names" > "$work/repo/.gitignore"
echo "ssh Server-Of-Mine" > "$work/repo/sample.txt"
check refuse "a private name, in any case"

echo "ssh another-server" > "$work/repo/sample.txt"
check accept "a name that is not in the list"

if [ "$failed" -ne 0 ]; then
    echo "guard-test: FAILED"
    exit 1
fi
echo "guard-test: ok"
