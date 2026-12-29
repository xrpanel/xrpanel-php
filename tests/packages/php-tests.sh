#!/usr/bin/env bash
# The tests of PHP itself, that come in its source, against our packages. They
# run as an ordinary user, with the php.ini and the extensions we deliver, and
# with opcache on, as in a site.
#
#   /source.tar.xz   the source, already checked
#   php-tests.txt    the tests that do not pass, and why
. "$(dirname "$0")/check.sh"
. "$(dirname "$0")/php-tests-list.sh"

php="$prefix/bin/php"
# Not shorter: a test of long names counts with the length of this one.
tree=/tmp/php-tests
results="$tree/results"

# What else goes in the environment.
more=()
# run WORKERS FILE...: what happened to each test goes to $results, and what
# PHP says about the ones that did not pass to the output.
run() {
    local workers="$1"
    shift
    (cd "$tree" && setpriv --reuid tester --regid tester --clear-groups \
        env "${more[@]}" HOME=/home/tester TEST_PHP_EXECUTABLE="$php" SKIP_SLOW_TESTS=1 NO_PHPTEST_SUMMARY=1 \
        "$php" run-tests.php -q "-j$workers" --offline --no-color --no-progress \
        -d opcache.enable_cli=1 -g FAIL,BORK,LEAK,WARN,SKIP --show-diff -W "$results" "$@" 2>&1)
}

# The directories of PHP itself, and the ones of the extensions we have.
directories() {
    local directory name ours
    ours="$(modules "$php")"
    printf '%s\n' Zend tests sapi/cli sapi/fpm
    for directory in "$tree"/ext/*/tests; do
        name="${directory%/tests}"
        name="${name##*/}"
        [ "$name" != opcache ] || name=zend_opcache
        ! grep -qx "$name" <<< "$ours" || echo "ext/$(basename "${directory%/tests}")"
    done
}

echo "-- preparing"
dnf -y -q install findutils gawk shadow-utils tar util-linux xz > /dev/null 2>&1
# Without the optional ones: some of the tests print all there is of something.
mapfile -t files < <(delivered_by_default)
check "the packages install" dnf -y --setopt=install_weak_deps=False install "${files[@]}"
useradd --create-home tester
mkdir "$tree"
check "the source opens" tar -xf /source.tar.xz -C "$tree" --strip-components=1
chown -R tester:tester "$tree"

echo "-- running"
mapfile -t all < <(directories)
echo "     ${all[*]}"
run "$(($(nproc) * 2))" "${all[@]}" > "$tree/first.log"
results_of "$results" "$tree" > /tmp/first
count() { cut -f 1 /tmp/first | grep -cx "$1"; }
echo "     passed $(count PASSED), skipped $(count SKIPPED), expected to fail $(count XFAILED)"
# With nothing to run nothing fails.
check "PHP ran its tests" test "$(count PASSED)" -gt 10000

# A test that fails only when the machine is busy says nothing about PHP: the
# ones that failed run again, one at a time.
mapfile -t again < <(bad /tmp/first | cut -d : -f 1 | sort -u)
if [ "${#again[@]}" -gt 0 ]; then
    run 1 "${again[@]}" > "$tree/second.log"
    results_of "$results" "$tree" > /tmp/second
else
    : > /tmp/second
fi
known "$PHP" "$(rpm -E '%{?rhel}')" < /tests/php-tests.txt > /tmp/known
echo "     not steady, passed when alone:"
comm -23 <(bad /tmp/first) <(bad /tmp/second) | sed 's/^/       /'
echo "     known, in php-tests.txt:"
comm -12 <(bad /tmp/second) <(cut -f 1 /tmp/known) | sed 's/^/       /'

echo "-- what matters"
check "no test fails that we do not know" same "" "$(comm -23 <(bad /tmp/second) <(cut -f 1 /tmp/known))"
check "the ones we know still fail" same "" "$(now_good /tmp/known /tmp/first /tmp/second)"

# The cryptography AlmaLinux does not accept: the same tests, with a policy that
# accepts it, only for them. PHP is good if they pass now.
mapfile -t again < <(comm -12 <(bad /tmp/second) <(of_kind policy /tmp/known))
echo "-- with old cryptography accepted"
if [ "${#again[@]}" -gt 0 ]; then
    more=(OPENSSL_CONF=/tests/old-cryptography.cnf)
    run 1 "${again[@]}" > "$tree/third.log"
    results_of "$results" "$tree" > /tmp/third
    echo "     pass now: $(grep -c '^PASSED' /tmp/third) of ${#again[@]}"
    check "nothing else is wrong with them" same "" "$(bad /tmp/third)"
    [ -z "$(bad /tmp/third)" ] || grep -v '^SKIP' "$tree/third.log" | head -c 60000
fi

echo "-- skipped, and why"
skipped < "$tree/first.log" | head -n 60
if [ "$failed" -ne 0 ]; then
    echo "-- what PHP says"
    head -c 200000 "$tree/second.log" 2> /dev/null | grep -v '^SKIP'
fi
finish
