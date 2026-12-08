#!/usr/bin/env bash
# T0.3 offline cross-build of the official libghostty-vt 1.0.2 source for
# x86_64-windows-gnu. The source and dependency tarballs are the hash-verified
# poc-linux materials; this script only reads them. No network is used:
# --system points at the unpacked offline dependency tree.
set -euo pipefail

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04
SRC="$BASE/poc-windows/reproduction-20261206/source/libghostty-vt-1.0.2"
DEPS="$BASE/poc-windows/reproduction-20261206/source/libghostty-vt-1.0.2-deps"
ZIG="$BASE/poc-linux/vendor/zig-x86_64-linux-0.17.1/zig"
CACHE=/tmp/codux-g4-repro-20261206-df75d5c8
PREFIX="$BASE/poc-windows/reproduction-20261206/install"
LOG="$BASE/poc-windows/reproduction-20261206/evidence/build-libghostty-windows.log"

# Zig's cache needs POSIX directory rename, which the /mnt/i 9p mount rejects.
# Keep the cache guest-local; persistent outputs go to the isolated prefix.
rm -rf "$CACHE"
mkdir -p "$CACHE/global" "$CACHE/local"
cd "$SRC"

{
    echo "zig=$("$ZIG" version)"
    echo "source=$SRC"
    echo "deps=$DEPS"
    echo "prefix=$PREFIX"
    echo "cache=$CACHE"
    echo "target=x86_64-windows-gnu"
    echo "abi=gnu (explicit; matches the official Windows prebuilt ABI)"
    echo "start=$(date -Is)"
    start=$(date +%s)
    ZIG_GLOBAL_CACHE_DIR="$CACHE/global" ZIG_LOCAL_CACHE_DIR="$CACHE/local" \
    "$ZIG" build --prefix "$PREFIX" --system "$DEPS" \
        -Dtarget=x86_64-windows-gnu \
        -Doptimize=ReleaseFast \
        -Dcpu=baseline \
        -Demit-lib-vt=true
    end=$(date +%s)
    echo "BUILD_SECONDS=$((end - start))"
    echo "== install tree =="
    find "$PREFIX" -maxdepth 4 \( -type f -o -type l \) -printf '%y %10s %p\n' 2>/dev/null | sort -k3
    echo "BUILD_COMPLETE"
} 2>&1 | tee "$LOG"
