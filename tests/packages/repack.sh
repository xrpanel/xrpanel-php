#!/usr/bin/env bash
# Packs again what is in /packages, with the next release number, into
# /upgrade: an update to install over the first ones. The files are the same,
# but for a mark at the end of php.ini, and nothing is compiled. The tests of
# the update need it; it is never delivered.
. "$(dirname "$0")/check.sh"

field() { rpm -qp --qf "$2" "$1"; }

repack() {
    local file="$1" name release next work
    name="$(field "$file" '%{NAME}')"
    release="$(field "$file" '%{RELEASE}')"
    next="$((${release%%.*} + 1)).${release#*.}"
    work="/tmp/repack/$name"
    mkdir -p "$work/files"
    # Installed in a directory of its own, which rpm takes for a whole system.
    rpm -i --nodeps --root "$work/files" "$file" || return 1
    if [ -f "$work/files$prefix/etc/php.ini" ]; then
        printf '\nuser_agent = "updated"\n' >> "$work/files$prefix/etc/php.ini"
    fi
    {
        field "$file" 'Name: %{NAME}\nVersion: %{VERSION}\nSummary: %{SUMMARY}\nLicense: %{LICENSE}\n'
        echo "Release: $next"
        echo "AutoReqProv: no"
        # What names this build of ours has to name the next one.
        field "$file" '[Requires: %{REQUIRENAME} %{REQUIREFLAGS:depflags} %{REQUIREVERSION}\n]' |
            grep -Ev '^Requires: (rpmlib|config)\(' | sed "s/-${release//./\\.}\$/-$next/"
        field "$file" '[Provides: %{PROVIDENAME} %{PROVIDEFLAGS:depflags} %{PROVIDEVERSION}\n]' |
            grep -Ev "^Provides: (config\(|$name(\(x86-64\))? )"
        printf '%%description\n%s\n%%install\n' "Packed again."
        # Without the database rpm left there.
        printf 'mkdir -p %%{buildroot}\ncd %s/files\ncp -a --parents opt %%{buildroot}\n' "$work"
        [ -d "$work/files/usr/share/licenses" ] && echo 'cp -a --parents usr/share/licenses %{buildroot}'
        echo '%files'
        field "$file" '[%{FILEMODES:perms} %{FILEFLAGS:fflags}| %{FILENAMES}\n]' |
            sed -E 's/^d[^|]*\| /%dir /; s/^[^|]* c[a-z]*\| /%config(noreplace) /; s/^[^|%]*\| //'
    } > "$work/package.spec"
    rpmbuild -bb --target x86_64 --define '_topdir /tmp/repack/build' --define '_rpmdir /upgrade' \
        --define '_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm' \
        --define '__os_install_post %{nil}' --define 'debug_package %{nil}' \
        --define '_build_id_links none' --define '_unpackaged_files_terminate_build 0' \
        "$work/package.spec" > "$work/log" 2>&1 ||
        { tail -n 20 "$work/log"; return 1; }
}

find /upgrade/ -name '*.rpm' -delete
mapfile -t files < <(find /packages/ -name '*.rpm' ! -name '*-devel-*')
[ "${#files[@]}" -gt 0 ] || { echo "FAIL no packages"; exit 1; }
for file in "${files[@]}"; do
    check "$(basename "$file")" repack "$file"
done
finish
