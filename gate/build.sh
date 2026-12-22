#!/usr/bin/env bash
# Items 1 and 2: compiles PHP once and packs the same tree twice, with
# rpmbuild and with nFPM. Runs in a clean AlmaLinux container, as root.
# Leaves in /out: rpm-r1/, rpm-r2/ (the same with a higher release, for the
# upgrade test), nfpm/ and report/10-build.md.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

GATE="$PWD"
WORK=/build
STAGE="$WORK/stage"
LISTS="$WORK/lists"
TIMES="$WORK/times"
LOG=/out/log
REPORT=/out/report/10-build.md
EL="$(rpm -E '%{rhel}')"
export WORK STAGE LISTS TIMES LOG EL

COMMON_CFLAGS="-O2 -g -march=$MARCH -mtune=generic -fstack-protector-strong -fstack-clash-protection -fcf-protection -Wp,-U_FORTIFY_SOURCE,-D_FORTIFY_SOURCE=2"
size_unstripped=0
size_stripped=0

install_dependencies() {
    dnf -y -q install dnf-plugins-core
    dnf config-manager --set-enabled crb
    dnf -y -q install --allowerasing \
        gcc gcc-c++ make autoconf pkgconf-pkg-config rpm-build redhat-rpm-config \
        tar xz gzip findutils diffutils file which gnupg2 binutils \
        libxml2-devel openssl-devel zlib-devel bzip2-devel libcurl-devel \
        sqlite-devel libicu-devel libxslt-devel libpng-devel \
        libjpeg-turbo-devel freetype-devel libwebp-devel readline-devel \
        libacl-devel
    # These may live in another repository, or nowhere, depending on the
    # release: a missing one is a finding (item 3), not the end of the gate.
    for name in oniguruma-devel libzip-devel libXpm-devel libsodium-devel; do
        dnf -y -q install "$name" || echo "$name" >> "$WORK/missing"
    done
}

missing() { grep -qx "$1" "$WORK/missing"; }

verify_signature() {
    local base="https://www.php.net/distributions"
    curl -fsSL "$base/php-$PHP_VERSION.tar.xz.asc" -o php.tar.xz.asc || return 1
    curl -fsSL "$base/php-keyring.gpg" -o keyring.gpg || return 1
    mkdir "$WORK/gnupg"
    chmod 0700 "$WORK/gnupg"
    gpg --homedir "$WORK/gnupg" --batch -q --import keyring.gpg || return 1
    gpg --homedir "$WORK/gnupg" --batch --status-fd 1 --verify php.tar.xz.asc php.tar.xz
}

fetch_sources() {
    cd "$WORK"
    fetch "https://www.php.net/distributions/php-$PHP_VERSION.tar.xz" "$PHP_SHA256" php.tar.xz
    # Informative here; the real build will pin the keys and stop on failure.
    verify_signature > "$LOG/signature.log" 2>&1 || echo "SIGNATURE-CHECK-FAILED" >> "$LOG/signature.log"
    tar xf php.tar.xz
}

build_sodium() {
    cd "$WORK"
    fetch "https://download.libsodium.org/libsodium/releases/libsodium-$SODIUM_VERSION.tar.gz" \
        "$SODIUM_SHA256" sodium.tar.gz
    tar xf sodium.tar.gz
    cd "libsodium-$SODIUM_VERSION"
    {
        ./configure --prefix=/opt/xrpanel/php --libdir="$LIBROOT" --disable-static \
            CFLAGS="$COMMON_CFLAGS"
        make -j"$(nproc)"
        make install
    } > "$LOG/sodium.log" 2>&1 || {
        tail -30 "$LOG/sodium.log"
        return 1
    }
    mkdir -p "$STAGE$LIBROOT"
    cp -a "$LIBROOT"/libsodium.so* "$STAGE$LIBROOT/"
    export PKG_CONFIG_PATH="$LIBROOT/pkgconfig"
}

configure_php() {
    cd "$WORK/php-$PHP_VERSION"
    local optional=()
    if missing oniguruma-devel; then optional+=(--disable-mbregex); fi
    if ! missing libzip-devel; then optional+=(--with-zip=shared); fi
    if ! missing libXpm-devel; then optional+=(--with-xpm); fi
    export EXTENSION_DIR="$PREFIX/lib/modules"
    export CFLAGS="$COMMON_CFLAGS -fPIE" CXXFLAGS="$COMMON_CFLAGS -fPIE"
    export LDFLAGS="-Wl,-z,relro -Wl,-z,now"
    # For the programs only: the modules are shared objects, and cannot be
    # linked as position-independent programs. Given to configure, and not to
    # make, because configure adds the alignment for huge pages to it.
    export EXTRA_LDFLAGS_PROGRAM="-pie"
    ./configure \
        --prefix="$PREFIX" --with-libdir="${LIBDIR_NAME:-lib64}" \
        --sysconfdir="$PREFIX/etc" --localstatedir=/var \
        --with-config-file-path="$PREFIX/etc" \
        --with-config-file-scan-dir="$PREFIX/etc/php.d" \
        --disable-rpath --without-pear --disable-cgi --disable-phpdbg \
        --enable-fpm --with-fpm-acl --enable-pcntl \
        --with-openssl --with-openssl-argon2 --with-mhash --with-zlib --with-bz2 --with-curl --with-gettext \
        --with-readline --enable-calendar --enable-exif --enable-ftp \
        --enable-sockets --enable-shmop --enable-sysvmsg --enable-sysvsem \
        --enable-sysvshm \
        --enable-opcache --enable-mysqlnd=shared --with-mysqli=shared,mysqlnd \
        --enable-pdo=shared --with-pdo-mysql=shared,mysqlnd \
        --with-sqlite3=shared --with-pdo-sqlite=shared \
        --enable-gd=shared --with-webp --with-jpeg --with-freetype \
        --enable-intl=shared --enable-mbstring=shared --enable-dom=shared \
        --enable-simplexml=shared --enable-xml=shared --enable-xmlreader=shared \
        --enable-xmlwriter=shared --with-xsl=shared --enable-bcmath=shared \
        --enable-soap=shared --with-sodium=shared \
        "${optional[@]}" > "$LOG/configure.log" 2>&1 || {
        tail -30 "$LOG/configure.log"
        return 1
    }
}

# PHP builds two lists of static extensions: one for the command line, and one
# without pcntl and readline, which only make sense there. It links the FPM
# with the first; sites must not have pcntl, so ours uses the second.
link_fpm_without_pcntl() {
    # shellcheck disable=SC2016  # make variables, not shell ones
    sed -i \
        -e '/^BUILD_FPM = /s/\$(PHP_BINARY_OBJS:\.lo=\.o)/$(PHP_SAPI_OBJS:.lo=.o)/' \
        -e '/^\$(SAPI_FPM_PATH):/s/\$(PHP_BINARY_OBJS)/$(PHP_SAPI_OBJS)/' Makefile
    if [ "$(grep -cE '^(BUILD_FPM = |\$\(SAPI_FPM_PATH\):).*PHP_SAPI_OBJS' Makefile)" != 2 ]; then
        echo "the FPM lines of the Makefile are not the expected ones" >&2
        return 1
    fi
}

compile_php() {
    link_fpm_without_pcntl
    make -j"$(nproc)" > "$LOG/make.log" 2>&1 || {
        grep -n -m5 'error' "$LOG/make.log" || true
        tail -30 "$LOG/make.log"
        return 1
    }
}

stage_php() {
    make install INSTALL_ROOT="$STAGE" > "$LOG/install.log" 2>&1
    local etc="$STAGE$PREFIX/etc"
    mkdir -p "$etc/php.d"
    # No site loads an extension by itself.
    sed -E 's/^;?enable_dl *=.*/enable_dl = Off/' php.ini-production > "$etc/php.ini"
    grep -qx 'enable_dl = Off' "$etc/php.ini"
    size_unstripped="$(du -sb "$STAGE" | cut -f1)"
    local path
    while IFS= read -r -d '' path; do
        if [[ "$(file -b "$path")" == ELF* ]]; then
            chmod 0755 "$path"
            strip --strip-unneeded "$path"
        fi
    done < <(find "$STAGE" -type f \( -perm -u+x -o -name '*.so*' \) -print0)
    size_stripped="$(du -sb "$STAGE" | cut -f1)"
}

# One list of absolute paths per package; both packers read the same lists.
split_packages() {
    local line words name needs entry module kind ini
    mkdir -p "$LISTS"
    while IFS= read -r line; do
        read -r -a words <<< "$line"
        name="${words[0]}"
        needs="${words[${#words[@]} - 1]}"
        : > "$WORK/one"
        for entry in "${words[@]:1:${#words[@]}-2}"; do
            module="${entry##*:}"
            kind=extension
            case "$entry" in *:zend:*) kind=zend_extension ;; esac
            if [ ! -f "$STAGE$PREFIX/lib/modules/$module.so" ]; then
                echo "$module" >> "$WORK/not-built"
                continue
            fi
            ini="$PREFIX/etc/php.d/${entry%%:*}-$module.ini"
            echo "$kind=$module" > "$STAGE$ini"
            printf '%s\n' "$PREFIX/lib/modules/$module.so" "$ini" >> "$WORK/one"
        done
        if [ -s "$WORK/one" ]; then
            cp "$WORK/one" "$LISTS/$name"
            echo "$needs" > "$WORK/needs-$name"
        fi
    done <<< "$EXTENSIONS"

    # Left out of every package: the samples of php-fpm.conf (the panel writes
    # its own) and the empty /var of the installer.
    (cd "$STAGE" && find . \( -type f -o -type l \) | sed 's/^\.//' |
        grep -Ev "^/var/|^$PREFIX/etc/php-fpm|\.l?a\$" | sort) > "$WORK/all"
    grep -E "^$PREFIX/(include/|lib/php/build/|bin/phpize|bin/php-config|php/man/man1/php(ize|-config))" \
        "$WORK/all" > "$LISTS/devel"
    if grep -q "^$LIBROOT/" "$WORK/all"; then grep "^$LIBROOT/" "$WORK/all" > "$LISTS/libsodium"; fi
    sort "$LISTS"/* > "$WORK/taken"
    comm -23 "$WORK/all" "$WORK/taken" > "$LISTS/base"
}

# A program that uses AVX2, which x86-64-v2 does not have. The processor test
# runs it first: an emulator that accepts it would prove nothing.
build_avx_control() {
    gcc -x c -O1 -o /out/avx-control - << 'EOF'
int main(void) {
    int in[8] = {1, 2, 3, 4, 5, 6, 7, 8}, out[8];
    __asm__ volatile("vmovdqu %1, %%ymm0; vpaddd %%ymm0, %%ymm0, %%ymm0;"
                     "vmovdqu %%ymm0, %0; vzeroupper"
                     : "=m"(out) : "m"(in) : "xmm0");
    return out[7] == 16 ? 0 : 1;
}
EOF
}

report() {
    echo "## 1. Build time and size"
    echo
    echo "PHP $PHP_VERSION, $(. /etc/os-release && echo "$PRETTY_NAME"), $(gcc --version | head -1), $(ld --version | head -1)."
    echo
    echo "| Phase | Time |"
    echo "| --- | --- |"
    cat "$TIMES"
    echo
    echo "Installed tree: $(mib "$size_unstripped") with debug information, $(mib "$size_stripped") without."
    echo
    echo "Build dependencies not found in BaseOS, AppStream or CRB: $(paste -sd' ' "$WORK/missing" | grep . || echo none)."
    echo
    echo "Modules that were not built: $(paste -sd' ' "$WORK/not-built" | grep . || echo none)."
    echo
    echo "Processor the programs ask for: $(readelf -n "$STAGE$PREFIX/bin/php" | sed -n 's/.*x86 ISA needed: //p' | grep . || echo unmarked)."
    echo
    echo "PHP API: \`$API\`. Signature of the PHP source:"
    echo
    echo '```'
    grep -E 'GOODSIG|VALIDSIG|BADSIG|ERRSIG|NO_PUBKEY|EXPKEYSIG|FAILED' "$LOG/signature.log" || echo "no result, see signature.log"
    echo '```'
    echo
    bash "$GATE/compare-packers.sh"
}

mkdir -p "$STAGE" "$LOG" /out/report
: > "$WORK/missing"
: > "$WORK/not-built"
: > "$TIMES"

say "build dependencies"
timed "Installing the build dependencies" install_dependencies
say "sources"
timed "Downloading and checking the sources" fetch_sources
if missing libsodium-devel; then
    say "libsodium $SODIUM_VERSION"
    timed "Compiling libsodium" build_sodium
fi
say "configure"
timed "PHP: configure" configure_php
say "make"
timed "PHP: make ($(nproc) processors)" compile_php
say "stage"
timed "Staging and stripping" stage_php
split_packages
build_avx_control

API="$(sed -n 's/^#define PHP_API_VERSION //p' "$STAGE$PREFIX/include/php/main/php.h")"
export API
say "rpmbuild"
timed "Packing with rpmbuild" bash "$GATE/package-rpm.sh" 1
bash "$GATE/package-rpm.sh" 2
say "nFPM"
timed "Packing with nFPM" bash "$GATE/package-nfpm.sh" 1
say "report"
report > "$REPORT"
