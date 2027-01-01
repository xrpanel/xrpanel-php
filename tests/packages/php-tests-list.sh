# shellcheck shell=bash
# Reads what the tests of PHP leave, and our list of the ones that do not pass.
# Apart from php-tests.sh so that make test can try it without any PHP. The
# fields are apart by a tab: some names have spaces.

# results_of FILE TREE: "PASSED ext/zip/tests/one.phpt" of each test. Where a
# test lends its place to others, each one is "the/first.phpt:the/other.phpt".
results_of() {
    awk -F '\t' -v tree="$2/" '/^[A-Z]+\t/ {
        gsub(tree, "", $2); sub(/^# /, "", $2); sub(/: /, ":", $2); print $1 "\t" $2
    }' "$1" | sort
}

# bad FILE: the tests that failed, and that PHP did not expect to. WARNED is one
# that PHP expected to fail, and passed.
bad() { awk -F '\t' '$1 !~ /^(PASSED|SKIPPED|XFAILED|WARNED)$/ { print $2 }' "$1" | sort -u; }

# known PHP SYSTEM < php-tests.txt: "test when" of what is about them.
known() {
    awk -F ' *[|] *' -v php="$1" -v almalinux="$2" '
        function about(list, one,   parts, count, i) {
            count = split(list, parts, " ")
            for (i = 1; i <= count; i++) if (parts[i] == "all" || parts[i] == one) return 1
            return 0
        }
        /^(#|$)/ { next }
        about($2, php) && about($3, almalinux) { print $1 "\t" $4 }' | sort -u
}

# of_kind KIND KNOWN: the tests with this "when".
of_kind() { awk -F '\t' -v kind="$1" '$2 == kind { print $1 }' "$2" | sort -u; }

# now_good KNOWN FIRST SECOND: the tests that should have failed and did not.
# The list would otherwise keep what nobody needs, and hide a failure tomorrow.
now_good() {
    comm -23 <({ of_kind always "$1"; of_kind policy "$1"; } | sort) <(bad "$3") |
        while IFS= read -r test; do grep -hFx "PASSED	$test" "$2" "$3"; done | cut -f 2 | sort -u
}

# skipped < LOG: how many times each reason was given.
skipped() {
    sed -n 's/^SKIP .* reason: *//p' | sort | uniq -c | sort -k 1,1nr -k 2
}
