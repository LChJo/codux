#!/usr/bin/env bash
# Probe Zig target syntax variants for glibc 2.28 (read-only; no outputs).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
echo "== zig targets (glibc-related) =="
"$Z" targets 2>/dev/null | grep -o '"glibc": [^,]*' | head -3
"$Z" targets 2>/dev/null | grep -o 'x86_64-linux-gnu[^"]*' | head -5
echo "== target variants =="
for t in \
  x86_64-linux-gnu.2.28 \
  x86_64-linux-gnu.2.28.0 \
  x86_64-unknown-linux-gnu.2.28 \
  x86_64-linux-gnu-2.28 ; do
  echo "--- $t ---"
  "$Z" cc -target "$t" -print-file-name=libc.so.6 2>&1 | head -3
done
echo "== zig build target query (dry help) =="
"$Z" build --help 2>&1 | grep -E -- '-Dtarget|target' | head -10
echo "== complete =="
