#!/usr/bin/env bash
# The tags of what was published in a channel, the newest first: testing-12. Says
# nothing when there is none.
#
#   scripts/last-published.sh testing [repository]
#
# Asks the repository, and not the copy here, that may not know the last ones.
set -euo pipefail

channel="${1:?usage: scripts/last-published.sh <channel> [repository]}"
repository="${2:-${XR_REPOSITORY:-https://github.com/xrpanel/xrpanel-php.git}}"
git ls-remote --tags --refs "$repository" "refs/tags/$channel-*" |
    sed -n "s#^.*refs/tags/\($channel-[1-9][0-9]*\)\$#\1#p" | sort -t - -k 2 -rn
