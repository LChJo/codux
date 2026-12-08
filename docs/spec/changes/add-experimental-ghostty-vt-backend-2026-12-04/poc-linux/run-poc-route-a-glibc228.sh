#!/usr/bin/env bash
# Rebuild and run the same route A PoC against the glibc-2.28-targeted static lib.
set -euo pipefail

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
cd "$BASE/poc"

"$BASE/vendor/rust-1.97.0/bin/rustc" --edition 2021 -O poc-route-a.rs \
  -o poc-route-a-glibc228 \
  -L native="$BASE/build/install-glibc228/lib" \
  -l static=ghostty-vt
ls -l poc-route-a-glibc228

echo "== GLIBC needs of the glibc228-linked binary =="
objdump -T poc-route-a-glibc228 2>/dev/null | grep -o "GLIBC_[0-9.]*" | sort -Vu

echo "=== run ==="
set +e
./poc-route-a-glibc228
rc=$?
set -e
echo "run_exit=$rc"
exit "$rc"
