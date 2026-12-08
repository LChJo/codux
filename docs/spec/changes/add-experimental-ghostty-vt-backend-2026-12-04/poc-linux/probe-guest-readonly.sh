#!/usr/bin/env bash
# Read-only guest probe for T0.2 recovery. No writes outside stdout.
set -u

echo "== identity =="
id -un
echo "== os-release =="
cat /etc/os-release 2>&1
echo "== uname =="
uname -a 2>&1
echo "== glibc =="
ldd --version 2>&1 | head -n 1
echo "== uptime =="
uptime 2>&1

echo "== build-related processes (name filter only) =="
ps -eo pid,ppid,stat,etime,comm --no-headers 2>/dev/null \
  | awk '$5 ~ /^(zig|rustc|cargo|rust-analyzer|tar|curl|wget|git|make|cmake|ninja|cc1|ld|clang|python3)$/ {print}'
echo "== total process count =="
ps -e --no-headers 2>/dev/null | wc -l

echo "== tools =="
for t in bash tar xz sha256sum python3 openssl curl git gcc cc ld make; do
  printf '%s=' "$t"
  command -v "$t" 2>/dev/null || echo MISSING
done

echo "== toolchain in PATH =="
for t in zig rustc cargo; do
  printf '%s=' "$t"
  command -v "$t" 2>/dev/null || echo MISSING
done

echo "== home toolchain dirs (metadata only) =="
for d in "$HOME/.cargo" "$HOME/.rustup" "$HOME/.cache/zig" "$HOME/.local/share/zig"; do
  if [ -e "$d" ]; then echo "EXISTS $d"; else echo "absent $d"; fi
done

echo "== /tmp leftovers matching build names (metadata only) =="
find /tmp -maxdepth 1 \( -name '*rust*' -o -name '*zig*' -o -name '*cargo*' -o -name '*ghostty*' -o -name '*.lock' -o -name 'tmp*' \) -printf '%M %u %TY-%Tm-%Td %TH:%TM %p\n' 2>/dev/null | head -n 40
echo "== /tmp top-level entry count =="
find /tmp -maxdepth 1 -mindepth 1 2>/dev/null | wc -l

echo "== workspace mount =="
mount 2>/dev/null | grep -E ' /mnt/[a-z] ' | head -n 5

echo "== poc-linux listing =="
ls -la /mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux 2>&1 | head -n 20
echo "== vendor listing =="
ls -la /mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux/vendor 2>&1 | head -n 30
echo "== rust prefix rustlib =="
ls /mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux/vendor/rust-1.97.0/lib/rustlib/x86_64-unknown-linux-gnu 2>&1
echo "PROBE_COMPLETE"
