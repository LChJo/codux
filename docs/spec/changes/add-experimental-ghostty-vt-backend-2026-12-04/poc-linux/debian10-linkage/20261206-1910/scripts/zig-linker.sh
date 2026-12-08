#!/usr/bin/env bash
# Rustc linker driver: Zig C linker pinned to the glibc 2.28 target.
# Logs the exact rustc link invocation, then delegates to `zig cc`.
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"
Z="$BASE/vendor/zig-x86_64-linux-0.17.1/zig"
CACHE=/tmp/codux-g3-20261206-zig-cache
mkdir -p "$CACHE/global" "$CACHE/local"

export ZIG_GLOBAL_CACHE_DIR="$CACHE/global"
export ZIG_LOCAL_CACHE_DIR="$CACHE/local"

{
  printf 'zig_linker_args_begin\n'
  printf '%s\n' "$@"
  printf 'zig_linker_args_end\n'
} >> "$ISO/evidence/rustc-link-args.log"

exec "$Z" cc -target x86_64-linux-gnu.2.28 "$@"
