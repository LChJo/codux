#!/usr/bin/env bash
# Read-only preflight for the Debian 10 linkage sub-delivery.
# No builds, no downloads, no writes outside stdout.
set -u

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"

echo "== probe timestamp =="
date -Is

echo "== identity =="
id
cat /etc/os-release | sed -n '1,4p'
uname -r
ldd --version | head -1
uptime

echo "== relevant build processes (comm match) =="
ps -eo pid=,comm= | grep -Ex '[[:space:]]*[0-9]+[[:space:]]+(zig|rustc|cargo|ld|ld\.lld|cc|gcc|g\+\+|make|tar|curl|wget|git)' || echo "none"

echo "== total processes =="
ps -e --no-headers | wc -l

echo "== guest /tmp entries matching build names =="
ls -1a /tmp 2>/dev/null | grep -Ei 'codux|zig|rust|cargo|ghostty|\.lock' || echo "none"

echo "== rustup/cargo state =="
ls -la /root/.rustup 2>/dev/null || echo "no /root/.rustup"
ls -la /root/.cargo 2>/dev/null || echo "no /root/.cargo"

echo "== vendored toolchain versions =="
"$BASE/vendor/zig-x86_64-linux-0.17.1/zig" version
"$BASE/vendor/rust-1.97.0/bin/rustc" --version
"$BASE/vendor/rust-1.97.0/bin/cargo" --version

echo "== glibc 2.28 target artifacts =="
ls -l "$BASE/build/install-glibc228/lib/libghostty-vt.a" \
       "$BASE/build/install-glibc228/lib/libghostty-vt.so.1.0.2"
sha256sum "$BASE/build/install-glibc228/lib/libghostty-vt.a"

echo "== source identity =="
grep -n 'minimum_zig_version' "$BASE/build/libghostty-vt-1.0.2/build.zig.zon"
grep -n '\.version' "$BASE/build/libghostty-vt-1.0.2/build.zig.zon" | head -3

echo "== workspace lock files (excluding source flake.lock) =="
find "$BASE" -maxdepth 4 \( -name '*.lock' -o -name '*.pid' -o -name '.cargo-lock' \) \
  -not -name 'flake.lock' -print 2>/dev/null | head -20
echo "(end locks)"

echo "== existing PoC binary dynamic symbol versions =="
cd "$BASE/poc" || exit 1
file poc-route-a-glibc228
objdump -T poc-route-a-glibc228 2>/dev/null | awk '/GLIBC_2\.34/ {print}'
echo "-- counts --"
objdump -T poc-route-a-glibc228 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort | uniq -c
echo "-- version needs section --"
readelf -V poc-route-a-glibc228 2>/dev/null | sed -n '/Version needs/,/^$/p' | head -60

echo "== static archive identity =="
ls -l "$BASE/build/install-glibc228/lib/libghostty-vt.a"
ar t "$BASE/build/install-glibc228/lib/libghostty-vt.a" | wc -l

echo "== probe complete =="
