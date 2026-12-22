#!/usr/bin/env bash
# The package manager refuses an extension with any PHP but its own.
. "$(dirname "$0")/check.sh"

base="$(package_file "$package-$PHP.*.rpm")" || exit 1
extension="$(package_file "$package-bcmath-$PHP.*.rpm")" || exit 1
version="$(rpm -qp --qf '%{VERSION}' "$base")"

# A PHP with nothing inside, that only has the name and another version.
other() {
    cat > /tmp/other.spec << EOF
Name: $package
Version: $1
Release: $2
Summary: Another PHP
License: None
%description
Another PHP.
%files
EOF
    rpmbuild -bb --define "_topdir /tmp/other" --define "_rpmdir /tmp/other-$1-$2" \
        --define '_build_name_fmt other.rpm' /tmp/other.spec > /tmp/other.log 2>&1 ||
        { cat /tmp/other.log >&2; exit 1; }
    echo "/tmp/other-$1-$2/other.rpm"
}
# Refused, and for this reason.
refused() {
    local output
    if output="$("$@" 2>&1)"; then
        echo "it was accepted"
        return 1
    fi
    echo "$output"
    grep -qF "$package = $version-" <<< "$output"
}

newer="$(other 99.0.0 1)" || exit 1
repacked="$(other "$version" 99.other)" || exit 1

check "an extension without PHP is refused" refused rpm -i "$extension"
check "with a newer PHP, too" refused rpm -i "$newer" "$extension"
check "and with the same PHP packed again" refused rpm -i "$repacked" "$extension"
check "with its own PHP it installs" rpm -i "$base" "$extension"
check "PHP alone is not updated, leaving it behind" refused rpm -U "$newer"
check "and nothing changed" same "$version" "$("$prefix/bin/php" -r 'echo bcadd("1", "1") === "2" ? PHP_VERSION : "";')"
finish
