#!/usr/bin/env bash
# Build the existing route A PoC with the glibc 2.28 Zig linker.
# Reuses the already-built static lib; does not rebuild libghostty-vt.
set -u
BASE=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
ISO="$BASE/debian10-linkage/20261206-1910"
RUSTC="$BASE/vendor/rust-1.97.0/bin/rustc"
SRC="$BASE/poc/poc-route-a.rs"
LIB="$BASE/build/install-glibc228/lib"
OUT="$ISO/out/poc-route-a-glibc28-ziglink"
TMP="$ISO/tmp"

mkdir -p "$TMP" "$ISO/out"
export TMPDIR="$TMP"
export TMP="$TMP"
export TEMP="$TMP"

echo "== identities =="
"$RUSTC" --version
"$BASE/vendor/zig-x86_64-linux-0.17.1/zig" version
sha256sum "$SRC" "$LIB/libghostty-vt.a"

echo "== rustc link =="
start=$(date +%s)
"$RUSTC" --edition 2021 -O "$SRC" \
  -o "$OUT" \
  -L native="$LIB" \
  -l static=ghostty-vt \
  -C linker="$ISO/scripts/zig-linker.sh"
rc=$?
end=$(date +%s)
echo "rustc_rc=$rc"
echo "rustc_seconds=$((end - start))"
if [ "$rc" -ne 0 ]; then exit "$rc"; fi

echo "== artifact =="
ls -l "$OUT"
file "$OUT"
echo "== ldd =="
ldd "$OUT" 2>&1 || true
echo "== GLIBC versions =="
objdump -T "$OUT" 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sort -Vu
echo "== GLIBC_2.34 symbols =="
objdump -T "$OUT" 2>/dev/null | awk '/GLIBC_2\.34/ {print}'
echo "== version needs =="
readelf -V "$OUT" 2>/dev/null | sed -n '/Version needs/,/^$/p' | head -60
echo "== run =="
"$OUT"
echo "run_rc=$?"
echo "== complete =="
