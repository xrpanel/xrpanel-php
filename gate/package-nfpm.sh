#!/usr/bin/env bash
# Packs the same staged tree with nFPM. nFPM does not look for dependencies,
# so the list comes from rpm's own scanner, run here on the same files.
#   package-nfpm.sh RELEASE
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

release="$1"
nfpm_dir="$WORK/nfpm"
mkdir -p "$nfpm_dir" /out/nfpm
if ! command -v nfpm > /dev/null; then
    fetch "https://github.com/goreleaser/nfpm/releases/download/v$NFPM_VERSION/nfpm_${NFPM_VERSION}_Linux_x86_64.tar.gz" \
        "$NFPM_SHA256" "$nfpm_dir/nfpm.tar.gz"
    tar xzf "$nfpm_dir/nfpm.tar.gz" -C "$nfpm_dir" nfpm
    PATH="$nfpm_dir:$PATH"
fi

contents() {
    local path type
    while IFS= read -r path; do
        if [ -L "$STAGE$path" ]; then
            printf -- '- {src: "%s", dst: "%s", type: symlink}\n' "$(readlink "$STAGE$path")" "$path"
            continue
        fi
        type=
        case "$path" in "$PREFIX"/etc/*) type=', type: "config|noreplace"' ;; esac
        printf -- '- {src: "%s", dst: "%s"%s, file_info: {mode: 0%s, owner: root, group: root}}\n' \
            "$STAGE$path" "$path" "$type" "$(stat -c %a "$STAGE$path")"
    done < "$1"
}

scanned() {
    sed "s#^#$STAGE#" "$1" | /usr/lib/rpm/rpmdeps --requires |
        grep -Ev '^(rpmlib\(|libsodium\.so)' | sort -u || true
}

depends() {
    local name="$1" needs
    scanned "$LISTS/$name"
    case "$name" in base | libsodium) return ;; esac
    echo "$PKG = $PHP_VERSION-$release.el$EL"
    if [ -f "$WORK/needs-$name" ]; then
        needs="$(cat "$WORK/needs-$name")"
        if [ "$needs" != - ]; then echo "$PKG-$needs = $PHP_VERSION-$release.el$EL"; fi
    fi
    if [ "$name" = sodium ] && [ -f "$LISTS/libsodium" ]; then
        echo "xr-lib-libsodium >= $SODIUM_VERSION"
    fi
}

for list in "$LISTS"/*; do
    name="${list##*/}"
    package="$PKG-$name" version="$PHP_VERSION" license=PHP-3.01
    case "$name" in
        base) package="$PKG" ;;
        libsodium) package=xr-lib-libsodium version="$SODIUM_VERSION" license=ISC ;;
    esac
    yaml="$nfpm_dir/$package.yaml"
    {
        cat << EOF
name: $package
arch: amd64
platform: linux
version: "$version"
version_schema: none
release: "$release.el$EL"
maintainer: xrpanel
description: The $name package of PHP $PHP_VERSION
license: $license
contents:
EOF
        contents "$list"
        if [ "$name" = base ]; then printf 'provides:\n- "%s(api) = %s"\n' "$PKG" "$API"; fi
        depends "$name" > "$nfpm_dir/depends"
        if [ -s "$nfpm_dir/depends" ]; then
            echo "depends:"
            sed 's/.*/- "&"/' "$nfpm_dir/depends"
        fi
    } > "$yaml"
    nfpm package --config "$yaml" --packager rpm --target /out/nfpm/ > "$LOG/nfpm.log" 2>&1 || {
        cat "$LOG/nfpm.log"
        exit 1
    }
done
cp "$nfpm_dir/$PKG.yaml" "$LOG/"
