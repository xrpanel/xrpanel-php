#!/usr/bin/env bash
# Tests tests/packages/php-tests-list.sh, and the list itself, without PHP.
set -euo pipefail
cd "$(dirname "$0")/.."
. tests/packages/php-tests-list.sh

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0
same() {
    if [ "$2" != "$3" ]; then
        printf 'FAIL %s\nexpected:\n%s\nfound:\n%s\n' "$1" "$2" "$3"
        failed=1
    fi
}

{
    printf 'PASSED\t/t/Zend/tests/good.phpt\n'
    printf 'SKIPPED\t/t/ext/gd/tests/skipped.phpt\n'
    printf 'XFAILED\t/t/ext/gd/tests/expected.phpt\n'
    printf 'WARNED\t/t/sapi/fpm/tests/better.phpt\n'
    printf 'FAILED\t/t/ext/zip/tests/bad one.phpt\n'
    printf 'BORKED\t/t/ext/soap/tests/broken.phpt\n'
    printf 'FAILED\t# /t/ext/pdo_sqlite/tests/common.phpt: /t/ext/pdo/tests/pdo_022.phpt\n'
} > "$work/raw"
results_of "$work/raw" /t > "$work/first"
same "what did not pass" "ext/pdo_sqlite/tests/common.phpt:ext/pdo/tests/pdo_022.phpt
ext/soap/tests/broken.phpt
ext/zip/tests/bad one.phpt" "$(bad "$work/first")"

cat > "$work/list" << 'EOF'
# a comment

every.phpt | all | all | always | it says so
two.phpt | 8.3 8.5 | 9 | sometimes | it says so
other.phpt | 8.4 | all | always | it says so
EOF
same "of 8.5 on 9" $'every.phpt\talways\ntwo.phpt\tsometimes' "$(known 8.5 9 < "$work/list")"
same "of 8.5 on 10" $'every.phpt\talways' "$(known 8.5 10 < "$work/list")"

printf 'a.phpt\talways\nb.phpt\talways\nc.phpt\tsometimes\nd.phpt\talways\ne.phpt\tpolicy\nf.phpt\tpolicy\n' > "$work/known"
printf 'PASSED\ta.phpt\nFAILED\tb.phpt\nPASSED\tc.phpt\nSKIPPED\td.phpt\nPASSED\te.phpt\nFAILED\tf.phpt\n' > "$work/one"
printf 'FAILED\tb.phpt\nFAILED\tf.phpt\n' > "$work/two"
same "only the ones that pass leave the list" "a.phpt
e.phpt" "$(now_good "$work/known" "$work/one" "$work/two")"

same "of one kind" "e.phpt
f.phpt" "$(of_kind policy "$work/known")"

same "why they were skipped" "2 no network
1 slow" "$(printf 'SKIP A [a.phpt] reason: slow\nPASS B\nSKIP C [c.phpt] reason: no network\nSKIP D [d.phpt] reason: no network\n' |
    skipped | sed 's/^ *//')"

# The list: five fields, a PHP we make, a system we have, and a reason.
lines="all $(find recipes/versions -name '*.toml' | sed 's#.*/##; s/\.toml$//' | sort | tr '\n' ' ')"
systems="all $(find recipes/systems -name '*.toml' | sed 's#.*almalinux-##; s/\.toml$//' | sort | tr '\n' ' ')"
same "every line of php-tests.txt" "" "$(awk -F ' *[|] *' -v lines="$lines" -v systems="$systems" '
    function known(list, all,   a, b, x, y, i, j, found) {
        x = split(list, a, " "); y = split(all, b, " ")
        for (i = 1; i <= x; i++) {
            found = 0
            for (j = 1; j <= y; j++) if (a[i] == b[j]) found = 1
            if (!found) return 0
        }
        return x > 0
    }
    /^(#|$)/ { next }
    NF != 5 || $1 !~ /[.]phpt$/ || !known($2, lines) || !known($3, systems) ||
        $4 !~ /^(always|sometimes|policy)$/ || length($5) < 10 || seen[$1, $2, $3]++ { print NR ": " $0 }
' tests/packages/php-tests.txt)"

[ "$failed" -eq 0 ] || exit 1
echo "php-tests-test: ok"
