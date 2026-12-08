#!/usr/bin/env bash
# Offline libghostty-vt 1.0.2 build for T0.2 PoC. No network: --system deps only.
set -euo pipefail

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
SRC="$BASE/build/libghostty-vt-1.0.2"
DEPS="$BASE/build/libghostty-vt-1.0.2-deps"
# Zig's cache needs POSIX directory rename, which the /mnt/i 9p mount rejects
# (AccessDenied). Use a guest-local temporary cache and remove it afterwards;
# persistent outputs still go to the isolated prefix below.
CACHE=/tmp/codux-t02-zig-cache
PREFIX="$BASE/build/install"
ZIG="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"

rm -rf "$CACHE"
mkdir -p "$CACHE/global" "$CACHE/local"
cd "$SRC"

echo "zig=$("$ZIG" version)"
echo "source=$(pwd)"
echo "deps=$DEPS"
echo "prefix=$PREFIX"
echo "cache=$CACHE"

start=$(date +%s)
ZIG_GLOBAL_CACHE_DIR="$CACHE/global" \
ZIG_LOCAL_CACHE_DIR="$CACHE/local" \
"$ZIG" build --prefix "$PREFIX" --system "$DEPS" -Doptimize=ReleaseFast -Dcpu=baseline
end=$(date +%s)
echo "BUILD_SECONDS=$((end - start))"

echo "== install tree =="
find "$PREFIX" -maxdepth 4 \( -type f -o -type l \) -printf '%y %10s %p\n' 2>/dev/null | sort -k3
echo "BUILD_COMPLETE"
