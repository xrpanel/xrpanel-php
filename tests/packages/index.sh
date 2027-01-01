#!/usr/bin/env bash
# The index comes from the recipes, and the packages come from rpm: this is
# where the two are compared. What the index says of them is in /index.
# It is about every line, and check.sh asks for one.
PHP=8.4
. "$(dirname "$0")/check.sh"

dnf -y -q install findutils > /dev/null 2>&1

declared="$(wc -l < /index)"
check "the index has packages" [ "$declared" -gt 0 ]
check "every file is in the index, and nothing else is" same \
    "$(cut -d '|' -f 1 /index | LC_ALL=C sort)" \
    "$(find /packages/ -name '*.rpm' -printf '%f\n' | LC_ALL=C sort)"

# The packages of ours each one asks rpm for. A library and the API of PHP have
# the name of what is inside, in parentheses.
asked() {
    rpm -qp --requires "$1" 2> /dev/null | sed -n -E 's/^(xr-(php|lib)[a-z0-9_-]*).*/\1/p' | LC_ALL=C sort -u
}
checked() {
    local file name version release arch size license needs path code=0
    while IFS='|' read -r file name version release arch size license needs; do
        path="$(find /packages/ -name "$file")"
        same "$name|$version|$release|$arch|$license" \
            "$(rpm -qp --qf '%{NAME}|%{VERSION}|%{RELEASE}|%{ARCH}|%{LICENSE}' "$path" 2> /dev/null)" || code=1
        same "$file $size" "$file $(stat -c %s "$path")" || code=1
        same "$file $(tr ' ' '\n' <<< "$needs" | grep . | LC_ALL=C sort | paste -sd' ')" \
            "$file $(asked "$path" | grep -vx "$name" | paste -sd' ')" || code=1
    done < /index
    return "$code"
}
check "what it says of the $declared packages is what rpm says" checked
finish
