#!/usr/bin/env bash
# Probe Zig 0.17.1 glibc version option syntax (read-only).
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
echo "== cc help glibc/target =="
"$Z" cc --help 2>&1 | grep -i -E 'glibc|target' | head -30
echo "== targets head =="
"$Z" targets 2>/dev/null | head -c 3000
echo
echo "== targets glibc mentions =="
"$Z" targets 2>/dev/null | grep -o 'glibc[^,]*' | head -10
echo "== strings glibc-version =="
strings "$Z" 2>/dev/null | grep -i -E 'glibc[-_ ]version|glibc version' | sort -u | head -20
echo "== complete =="
