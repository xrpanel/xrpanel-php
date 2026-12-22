#!/usr/bin/env bash
# Every script parses, and shellcheck agrees where it is installed.
set -u
cd "$(dirname "$0")/.." || exit 2

failed=0
scripts="$(git ls-files --cached --others --exclude-standard '*.sh')"
for script in $scripts; do
    bash -n "$script" || failed=1
done

if command -v shellcheck >/dev/null 2>&1; then
    # shellcheck disable=SC2086  # one word per script, no spaces in names
    shellcheck -x $scripts || failed=1
else
    echo "syntax-test: shellcheck not installed, only parsed (CI runs it)"
fi

if [ "$failed" -ne 0 ]; then
    echo "syntax-test: FAILED"
    exit 1
fi
echo "syntax-test: ok"
