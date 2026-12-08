#!/usr/bin/env bash
# Build libghostty-vt 1.0.2 for a glibc 2.28 baseline target (Debian 10 clue).
# Offline: --system deps only. Reuses the guest-local Zig cache from the first build.
set -euo pipefail

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
SRC="$BASE/build/libghostty-vt-1.0.2"
DEPS="$BASE/build/libghostty-vt-1.0.2-deps"
CACHE=/tmp/codux-t02-zig-cache
PREFIX="$BASE/build/install-glibc228"
ZIG="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"

mkdir -p "$CACHE/global" "$CACHE/local"
cd "$SRC"

echo "zig=$("$ZIG" version)"
echo "target=x86_64-linux-gnu.2.28"
echo "prefix=$PREFIX"

start=$(date +%s)
ZIG_GLOBAL_CACHE_DIR="$CACHE/global" \
ZIG_LOCAL_CACHE_DIR="$CACHE/local" \
"$ZIG" build --prefix "$PREFIX" --system "$DEPS" \
  -Doptimize=ReleaseFast -Dcpu=baseline \
  -Dtarget=x86_64-linux-gnu.2.28
end=$(date +%s)
echo "BUILD_SECONDS=$((end - start))"

echo "== install tree (lib) =="
find "$PREFIX/lib" -maxdepth 2 \( -type f -o -type l \) -printf '%y %10s %p\n' 2>/dev/null | sort -k3
echo "== GLIBC needs =="
objdump -T "$PREFIX/lib/libghostty-vt.so.1.0.2" 2>/dev/null | grep -o "GLIBC_[0-9.]*" | sort -Vu
echo "BUILD_COMPLETE"
