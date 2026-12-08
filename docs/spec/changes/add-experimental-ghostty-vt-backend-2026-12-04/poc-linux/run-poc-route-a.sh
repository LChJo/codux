#!/usr/bin/env bash
# Compile and run the route A thin-FFI PoC against the locally built static lib.
set -euo pipefail

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
cd "$BASE/poc"

start=$(date +%s)
"$BASE/vendor/rust-1.97.0/bin/rustc" --edition 2021 -O poc-route-a.rs \
  -o poc-route-a \
  -L native="$BASE/build/install/lib" \
  -l static=ghostty-vt
end=$(date +%s)
echo "rustc_seconds=$((end - start))"
ls -l poc-route-a

echo "=== run ==="
set +e
./poc-route-a
rc=$?
set -e
echo "run_exit=$rc"
exit "$rc"
