#!/usr/bin/env bash
# Final read-only state check, explicit markers (read-only).
set -u
echo "MARK_BEGIN"
echo "DATE=$(date -Is)"
echo "UPTIME=$(uptime)"
echo "PROC_COUNT=$(ps -e --no-headers 2>/dev/null | wc -l)"
echo "RELEVANT_BEGIN"
ps -eo pid=,comm= 2>/dev/null | grep -Ex '[[:space:]]*[0-9]+[[:space:]]+(zig|rustc|cargo|ld|ld\.lld|cc|gcc|g\+\+|make|tar|curl|wget|git)' || echo "none"
echo "RELEVANT_END"
echo "TMP_BEGIN"
ls -1a /tmp 2>/dev/null | head -30
echo "TMP_END"
echo "ROOT_ZIG_CACHE=$(ls -ld /root/.cache/zig 2>/dev/null || echo none)"
echo "WSL_DISTRO=$(cat /etc/os-release | head -1)"
echo "MARK_END"
