#!/usr/bin/env bash
set -euo pipefail
printf '== guest final process inventory before cache cleanup ==\n'
ps -eo pid,comm,args
conflicts=$(ps -eo comm= | awk '$1 ~ /^(zig|rustc|cargo|ld|lld|link|cc|gcc|make|tar|curl|wget|git)$/ {print}')
test -z "$conflicts"
CACHE=/tmp/codux-g4-repro-20261206-df75d5c8
# This path was absent at preflight and was created by this work's sole build.
if test -e "$CACHE"; then
    test -d "$CACHE"
    du -sh "$CACHE"
    rm -rf -- "$CACHE"
    printf 'CACHE_REMOVED=%s\n' "$CACHE"
else
    printf 'CACHE_ALREADY_ABSENT=%s\n' "$CACHE"
fi
test ! -e "$CACHE"
printf 'CACHE_ABSENT=%s\n' "$CACHE"
printf '== guest final temporary lock inventory ==\n'
find /tmp -maxdepth 4 -type f \( -name '*.lock' -o -name '*.pid' -o -name '.cargo-lock' \) -print
locks=$(find /tmp -maxdepth 4 -type f \( -name '*.lock' -o -name '*.pid' -o -name '.cargo-lock' \) -print)
test -z "$locks"
printf 'GUEST_FINAL_PASS\n'
