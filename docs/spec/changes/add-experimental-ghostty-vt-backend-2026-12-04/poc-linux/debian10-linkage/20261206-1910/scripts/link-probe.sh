#!/usr/bin/env bash
# Minimal Zig C link probe for the glibc 2.28 target.
# Cache is guest-local because 9p/drvfs cannot host Zig's rename-based cache (G15).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
CACHE=/tmp/codux-g3-20261206-zig-cache
mkdir -p "$CACHE/global" "$CACHE/local" "$ISO/out"

export ZIG_GLOBAL_CACHE_DIR="$CACHE/global"
export ZIG_LOCAL_CACHE_DIR="$CACHE/local"

echo "== zig version =="
"$Z" version
echo "== link probe =="
set -x
"$Z" cc -target x86_64-linux-gnu.2.28 -o "$ISO/out/link-probe" "$ISO/scripts/link-probe.c" -lpthread -ldl
rc=$?
set +x
echo "link_rc=$rc"
if [ "$rc" -ne 0 ]; then exit "$rc"; fi

echo "== file =="
file "$ISO/out/link-probe"
echo "== ldd =="
ldd "$ISO/out/link-probe" 2>&1
echo "== GLIBC versions =="
objdump -T "$ISO/out/link-probe" 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort -Vu
echo "== GLIBC_2.34 symbols =="
objdump -T "$ISO/out/link-probe" 2>/dev/null | awk '/GLIBC_2\.34/ {print}' || true
echo "== run =="
"$ISO/out/link-probe"
echo "run_rc=$?"
echo "== complete =="
