#!/usr/bin/env bash
# The packages after they are signed, in a system that knows the public key. In
# /unsigned are the same ones before that, and in /stranger one that was signed
# with another key.
PHP=8.4
. "$(dirname "$0")/check.sh"

dnf -y -q install findutils > /dev/null 2>&1
mapfile -t files < <(find /packages/ -name '*.rpm' | LC_ALL=C sort)
mapfile -t unsigned < <(find /unsigned/ -name '*.rpm' | LC_ALL=C sort)
known="$(mktemp -d)"
nobody="$(mktemp -d)"
rpmkeys --dbpath "$known" --import /public.asc
rpmkeys --dbpath "$nobody" --initdb 2> /dev/null

# What rpm says of each file, without its name.
signatures() {
    local database="$1"
    shift
    rpmkeys --dbpath "$database" --checksig "$@" 2> /dev/null | sed 's/^.*\.rpm: //' | LC_ALL=C sort -u
}
# What is in a package, and who made it, but not who signed it.
inside() { rpm -qp --nosignature --qf '%{NAME} %{SHA256HEADER} %{PAYLOADDIGEST}\n' "$@" 2> /dev/null; }

check "there are packages" [ "${#files[@]}" -gt 0 ]
check "every one has a good signature" same "digests signatures OK" "$(signatures "$known" "${files[@]}")"
check "without the key, rpm does not believe it" not same "digests signatures OK" "$(signatures "$nobody" "${files[0]}")"
check "before, there was none" same "digests OK" "$(signatures "$known" "${unsigned[@]}")"
check "the one of another key is not good" not same "digests signatures OK" "$(signatures "$known" /stranger/*.rpm)"
check "signing changes nothing inside" same "$(inside "${unsigned[@]}")" "$(inside "${files[@]}")"

# As a server that only installs what is signed.
install() { dnf -y --setopt=install_weak_deps=False --setopt=localpkg_gpgcheck=1 install "$@"; }
base="$(package_file "$package-$PHP.*.rpm")" || exit 1
check "without the key, it does not install" not install "$base"
rpm --import /public.asc
check "with the key, it does" install "$base"
check "and it works" silent "$prefix/bin/php" -v
check "one without a signature does not install" not install /unsigned/"$package"-gmp-*.rpm
check "nor one of another key" not install /stranger/*.rpm
check "the same one, signed, does" install /packages/"$package"-gmp-*.rpm
finish
