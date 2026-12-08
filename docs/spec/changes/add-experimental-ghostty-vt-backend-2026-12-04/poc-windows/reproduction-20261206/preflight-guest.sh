#!/usr/bin/env bash
set -euo pipefail
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04
ROOT="$BASE/poc-windows/reproduction-20261206"
CACHE=/tmp/codux-g4-repro-20261206-df75d5c8
printf '== platform ==\n'
uname -a
cat /etc/os-release
ldd --version | awk 'NR == 1 {print}'
printf '== process inventory ==\n'
ps -eo pid,comm,args
conflicts=$(ps -eo comm= | awk '$1 ~ /^(zig|rustc|cargo|ld|lld|link|cc|gcc|make|tar|curl|wget|git)$/ {print}')
test -z "$conflicts"
printf '== temporary lock inventory ==\n'
find /tmp -maxdepth 4 -type f \( -name '*.lock' -o -name '*.pid' -o -name '.cargo-lock' \) -print
locks=$(find /tmp -maxdepth 4 -type f \( -name '*.lock' -o -name '*.pid' -o -name '.cargo-lock' \) -print)
test -z "$locks"
test ! -e "$CACHE"
printf '== workspace mapping ==\n'
realpath "$ROOT"
findmnt -T "$ROOT" -o TARGET,SOURCE,FSTYPE,OPTIONS
sha256sum "$BASE/poc-linux/vendor/libghostty-vt-1.0.2.tar.gz" "$BASE/poc-linux/vendor/libghostty-vt-1.0.2-deps.tar.gz" "$BASE/poc-linux/vendor/zig-x86_64-linux-0.17.1.tar.xz"
printf 'zig='; "$BASE/poc-linux/vendor/zig-x86_64-linux-0.17.1/zig" version
printf 'GUEST_PREFLIGHT_PASS\n'
