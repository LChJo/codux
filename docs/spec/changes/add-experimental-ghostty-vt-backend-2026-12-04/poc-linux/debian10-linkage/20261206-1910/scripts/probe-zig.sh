#!/usr/bin/env bash
# Probe Zig 0.17.1 target/stub capability for glibc 2.28 (read-only).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
echo "== zig version =="
"$Z" version
echo "== zig cc help (target-related) =="
"$Z" cc --help 2>&1 | grep -E -- '-target|--sysroot|-print-file-name' | head -10
echo "== print-file-name =="
"$Z" cc -target x86_64-linux-gnu.2.28 -print-file-name=libc.so.6 2>&1
"$Z" cc -target x86_64-linux-gnu.2.28 -print-file-name=libgcc_s.so.1 2>&1
"$Z" cc -target x86_64-linux-gnu.2.28 -print-file-name=libpthread.so.0 2>&1
echo "== glibc dirs =="
ls "$BASE/vendor/zig-x86_64-linux-0.17.1/lib/libc/glibc" | head -20
echo "== glibc stub-like files =="
find "$BASE/vendor/zig-x86_64-linux-0.17.1/lib/libc/glibc" -maxdepth 2 -type f | head -20
echo "== complete =="
