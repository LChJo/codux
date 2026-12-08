#!/usr/bin/env bash
# Final read-only state check after the linkage build.
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"

echo "== timestamp =="
date -Is
echo "== relevant processes =="
ps -eo pid=,comm= | grep -Ex '[[:space:]]*[0-9]+[[:space:]]+(zig|rustc|cargo|ld|ld\.lld|cc|gcc|g\+\+|make|tar|curl|wget|git)' || echo "none"
echo "== total processes =="
ps -e --no-headers | wc -l
echo "== guest caches created/used =="
ls -ld /tmp/codux-g3-20261206-zig-cache 2>/dev/null || echo "no /tmp/codux-g3-20261206-zig-cache"
ls -ld /root/.cache/zig 2>/dev/null || echo "no /root/.cache/zig"
find /root/.cache/zig -maxdepth 2 -newermt '2026-12-06 19:00' -printf '%TY-%Tm-%Td %TH:%TM %p\n' 2>/dev/null | head -10
echo "== workspace locks (excluding source flake.lock) =="
find "$BASE" -maxdepth 5 \( -name '*.lock' -o -name '*.pid' -o -name '.cargo-lock' \) -not -name 'flake.lock' -print 2>/dev/null | head -20
echo "(end locks)"
echo "== new artifact identity =="
sha256sum "$ISO/out/poc-route-a-glibc28-ziglink"
readelf -n "$ISO/out/poc-route-a-glibc28-ziglink" 2>/dev/null | sed -n '/Build ID/p'
echo "== complete =="
