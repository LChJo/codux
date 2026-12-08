#!/usr/bin/env bash
# Run libghostty-vt's own library test target offline (normal tests only).
set -euo pipefail

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
SRC="$BASE/build/libghostty-vt-1.0.2"
DEPS="$BASE/build/libghostty-vt-1.0.2-deps"
CACHE=/tmp/codux-t02-zig-cache
ZIG="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"

mkdir -p "$CACHE/global" "$CACHE/local"
cd "$SRC"

start=$(date +%s)
set +e
ZIG_GLOBAL_CACHE_DIR="$CACHE/global" \
ZIG_LOCAL_CACHE_DIR="$CACHE/local" \
"$ZIG" build test-lib-vt --system "$DEPS"
rc=$?
set -e
end=$(date +%s)
echo "TEST_EXIT=$rc"
echo "TEST_SECONDS=$((end - start))"
exit "$rc"
