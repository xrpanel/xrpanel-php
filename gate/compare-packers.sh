#!/usr/bin/env bash
# Item 2: what rpmbuild and nFPM made of the same tree. Prints markdown.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

query() { rpm -qp --qf "$2" "$1" 2> /dev/null; }
# config(...) is a package that requires itself: rpmbuild writes it, nFPM does
# not, and it changes nothing.
requires() { rpm -qp --requires "$1" 2> /dev/null | grep -Ev '^(rpmlib|config)\(' | sort -u; }
# Directories are declared in the spec only: the files are what has to match.
listing() {
    rpm -qp --qf '[%{FILEMODES:perms} %{FILEUSERNAME}:%{FILEGROUPNAME} %{FILEFLAGS:fflags} %{FILENAMES}\n]' "$1" 2> /dev/null |
        grep -v '^d' | sort
}
joined() { paste -sd, | sed 's/,/, /g'; }
find_other() {
    local file
    for file in /out/nfpm/*.rpm; do
        if [ "$(query "$file" '%{NAME}')" = "$1" ]; then
            echo "$file"
            return
        fi
    done
}

differences="$WORK/differences"
: > "$differences"
echo "## 2. rpmbuild and nFPM"
echo
echo "| Package | rpmbuild | nFPM | Only rpmbuild requires | Only nFPM requires | Same files, modes, owners and flags |"
echo "| --- | --- | --- | --- | --- | --- |"
for one in /out/rpm-r1/*.rpm; do
    name="$(query "$one" '%{NAME}')"
    other="$(find_other "$name")"
    if [ -z "$other" ]; then
        echo "| $name | $(mib "$(stat -c %s "$one")") | missing | | | |"
        continue
    fi
    only_one="$(comm -23 <(requires "$one") <(requires "$other") | joined)"
    only_other="$(comm -13 <(requires "$one") <(requires "$other") | joined)"
    same=NO
    if [ "$(listing "$one")" = "$(listing "$other")" ]; then
        same=yes
    else
        {
            echo "$name:"
            diff <(listing "$one") <(listing "$other") | grep '^[<>]' | head -6 || true
        } >> "$differences"
    fi
    echo "| $name | $(mib "$(stat -c %s "$one")") | $(mib "$(stat -c %s "$other")") | ${only_one:-none} | ${only_other:-none} | $same |"
done
echo
if [ -s "$differences" ]; then
    echo "Differences in the files (\`<\` rpmbuild, \`>\` nFPM):"
    echo
    echo '```'
    cat "$differences"
    echo '```'
    echo
fi
echo "What the base package requires, as rpmbuild found it:"
echo
echo '```'
requires "$(find /out/rpm-r1 -name "$PKG-$PHP_VERSION-*.rpm")"
echo '```'
