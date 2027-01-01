#!/usr/bin/env bash
# Refuses to let private things into a public repository:
#
#   - private keys, in PEM or OpenPGP form, and the ones of the index;
#   - IPv4 addresses, other than loopback, 0.0.0.0 and the ranges reserved
#     for documentation (RFC 5737);
#   - the names listed in .private-names, one per line. That file is
#     ignored by git: listing the names here would publish them.
#
# It looks at every file git tracks or would add. A line that must stay
# carries the marker "guard:allow".
#
#   scripts/guard.sh [directory]
#
# Runs with the bash 3.2 of macOS.
set -u

cd "${1:-$(dirname "$0")/..}" || exit 2
git rev-parse --git-dir >/dev/null 2>&1 || { echo "guard: not a git repository" >&2; exit 2; }

found=0

# search LABEL PATTERN [extra git-grep options]
search() {
    label="$1"
    pattern="$2"
    shift 2
    hits="$(git grep --untracked -nIE "$@" -e "$pattern" -- . | grep -v 'guard:allow')"
    if [ -n "$hits" ]; then
        echo "guard: $label" >&2
        # The content is not repeated: the output of CI is public too.
        echo "$hits" | cut -d: -f1,2 | sed 's/^/  /' >&2
        found=1
    fi
}

search "private key" '-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY( BLOCK)?-----'
# The one that signs the index: the field of its file, or how every key of
# ed25519 begins in base64.
search "private key of the index" '(^|[^a-z0-9_])pkcs8=[A-Za-z0-9+/]{32}|M(FE|C4)CAQ[AE]wBQYDK2Vw'

# Loopback, "any" and documentation addresses are dropped before matching.
octet='(25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])'
addresses="$(
    git grep --untracked -nIE -e "(^|[^0-9.])$octet(\.$octet){3}([^0-9.]|\$)" -- . |
        grep -v 'guard:allow' |
        sed -E "s/(^|[^0-9.])(127\.[0-9]+\.[0-9]+\.[0-9]+|0\.0\.0\.0|192\.0\.2\.[0-9]+|198\.51\.100\.[0-9]+|203\.0\.113\.[0-9]+)/\1/g" |
        grep -E "(:|[^0-9.])$octet(\.$octet){3}([^0-9.]|\$)"
)"
if [ -n "$addresses" ]; then
    echo "guard: IP address" >&2
    echo "$addresses" | cut -d: -f1,2 | sed 's/^/  /' >&2
    found=1
fi

if [ -f .private-names ]; then
    while IFS= read -r name || [ -n "$name" ]; do
        case "$name" in '' | '#'*) continue ;; esac
        # -F: a name is text, not a pattern.
        hits="$(git grep --untracked -nIiF -e "$name" -- . | grep -v 'guard:allow')"
        if [ -n "$hits" ]; then
            echo "guard: private name" >&2
            echo "$hits" | cut -d: -f1,2 | sed 's/^/  /' >&2
            found=1
        fi
    done < .private-names
elif [ -z "${CI:-}" ]; then
    echo "guard: no .private-names file; private server names were not checked"
fi

if [ "$found" -ne 0 ]; then
    echo "guard: FAILED" >&2
    exit 1
fi
echo "guard: ok"
