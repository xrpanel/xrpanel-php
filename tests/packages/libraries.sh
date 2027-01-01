#!/usr/bin/env bash
# The packages of our own libraries: only PHP sees them, and an extension does
# not go in without its library, nor with one that is too old.
. "$(dirname "$0")/check.sh"

directory="${prefix%/*}/lib"
dnf -y -q install findutils > /dev/null 2>&1
mapfile -t libraries < <(cut -d '|' -f 5 /contents | tr ' ' '\n' | grep . | sort -u)
[ "${#libraries[@]}" -gt 0 ] || { echo "FAIL /contents has no library"; exit 1; }

outside() { rpm -qlp "$1" | grep -Ev "^(/opt/xrpanel(/php)?|$directory(/lib[^/]*\.so\.[0-9.]+)?|/usr/share/licenses/.*)$"; }
offered() { rpm -qp --provides "$1" | grep -Ev "^$2( |\(|$)"; }

files=()
for library in "${libraries[@]}"; do
    echo "-- $library"
    file="$(package_file "$library-[0-9]*.rpm")" || exit 1
    files+=("$file")
    check "no script of installation" same "" "$(rpm -qp --scripts --triggers "$file")"
    check "nothing outside its directory" same "" "$(outside "$file")"
    check "nothing is offered to the system" same "" "$(offered "$file" "$library")"
    check "it has its license" grep -qE "^/usr/share/licenses/[^/]*/(README-)?LICENSE" <<< "$(rpm -qlp "$file")"
done

echo "-- in the system"
check "they install" dnf -y --setopt=install_weak_deps=False install "${files[@]}"
check "the system does not know them" same "" "$(ldconfig && ldconfig -p | grep /opt/)"
check "what they use is found" same "" \
    "$(find "$directory" -name '*.so.*' -type f -exec ldd {} + | grep 'not found')"
check "they are removed" rpm -e "${libraries[@]}"
check "nothing is left" not test -e "$directory"

echo "-- with an extension"
base="$(package_file "$package-$PHP.*.rpm")" || exit 1
extension="$(package_file "$package-sodium-$PHP.*.rpm")" || exit 1
refused() {
    local output
    if output="$("$@" 2>&1)"; then
        echo "it was accepted"
        return 1
    fi
    echo "$output"
    grep -qF 'xr-lib-libsodium(libsodium.so.' <<< "$output"
}
check "without its library it is refused" refused rpm -i --test "$base" "$extension"
finish
