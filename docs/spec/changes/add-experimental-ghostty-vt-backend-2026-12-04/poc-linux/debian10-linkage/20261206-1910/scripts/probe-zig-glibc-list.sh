#!/usr/bin/env bash
# Print Zig 0.17.1 glibc target list (read-only).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
"$Z" targets 2>/dev/null | sed -n '/\.glibc = \.{/,/},/p' | head -60
echo "== cc verbose target parse =="
"$Z" cc -target x86_64-linux-gnu.2.28 -v -c -x c /dev/null -o /dev/null 2>&1 | head -20
echo "== try -target with -- =="
"$Z" cc --target=x86_64-linux-gnu.2.28 -print-file-name=libc.so.6 2>&1 | head -3
echo "== complete =="
