#!/usr/bin/env bash
# Read-only ABI/link inspection of the route A artifacts.
set -u

BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux

echo "== ldd poc =="
ldd "$BASE/poc/poc-route-a" 2>&1

echo "== ghostty .so GLIBC version needs =="
objdump -T "$BASE/build/install/lib/libghostty-vt.so.1.0.2" 2>/dev/null | grep -o "GLIBC_[0-9.]*" | sort -Vu

echo "== poc binary GLIBC version needs =="
objdump -T "$BASE/poc/poc-route-a" 2>/dev/null | grep -o "GLIBC_[0-9.]*" | sort -Vu

echo "== static archive undefined symbols (sample) =="
nm -u "$BASE/build/install/lib/libghostty-vt.a" 2>/dev/null | grep -E "@GLIBC" | head -n 20

echo "== archive members (first 10) =="
ar t "$BASE/build/install/lib/libghostty-vt.a" 2>/dev/null | head -n 10

echo "== file types =="
file "$BASE/poc/poc-route-a" "$BASE/build/install/lib/libghostty-vt.a" \
  "$BASE/build/install/lib/libghostty-vt.so.1.0.2" 2>&1

echo "== exported ghostty_* count =="
nm -D --defined-only "$BASE/build/install/lib/libghostty-vt.so.1.0.2" 2>/dev/null \
  | grep -c " ghostty_"
