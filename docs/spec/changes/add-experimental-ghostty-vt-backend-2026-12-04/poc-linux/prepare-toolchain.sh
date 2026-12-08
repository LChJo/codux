#!/usr/bin/env bash
# T0.2 recovery: finish the isolated Rust toolchain layout inside poc-linux/vendor.
# Inputs are the already-verified local tarballs; no downloads, no system changes.
set -euo pipefail

VENDOR=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux/vendor
PREFIX="$VENDOR/rust-1.97.0"
STD_SRC="$VENDOR/rust-std-1.97.0-x86_64-unknown-linux-gnu/rust-std-x86_64-unknown-linux-gnu"
CARGO_SRC="$VENDOR/cargo-1.97.0-x86_64-unknown-linux-gnu/cargo"
TARGET_LIB="$PREFIX/lib/rustlib/x86_64-unknown-linux-gnu/lib"

echo "== pre-state =="
ls "$PREFIX/lib/rustlib/x86_64-unknown-linux-gnu" 2>&1 || true
if [ -d "$TARGET_LIB" ]; then echo "std lib: PRESENT"; else echo "std lib: ABSENT"; fi
if [ -x "$PREFIX/bin/cargo" ]; then echo "cargo: PRESENT"; else echo "cargo: ABSENT"; fi
if [ -d "$STD_SRC" ]; then echo "rust-std unpacked dir: PRESENT"; else echo "rust-std unpacked dir: ABSENT"; fi

echo "== step 1: merge rust-std (correct inner path) =="
if [ -d "$TARGET_LIB" ]; then
  echo "skip: std lib already present"
else
  test -d "$STD_SRC/lib/rustlib/x86_64-unknown-linux-gnu/lib"
  cp -a "$STD_SRC/." "$PREFIX/"
  echo "merged rust-std from $STD_SRC"
fi

echo "== step 2: extract cargo tarball =="
if [ -d "$CARGO_SRC" ]; then
  echo "skip: cargo unpacked dir already present"
else
  tar -xJf "$VENDOR/cargo-1.97.0-x86_64-unknown-linux-gnu.tar.xz" -C "$VENDOR"
  echo "extracted cargo tarball"
fi

echo "== step 3: merge cargo =="
if [ -x "$PREFIX/bin/cargo" ]; then
  echo "skip: cargo binary already present"
else
  cp -a "$CARGO_SRC/." "$PREFIX/"
  echo "merged cargo from $CARGO_SRC"
fi

echo "== step 4: post-state =="
ls "$PREFIX/lib/rustlib/x86_64-unknown-linux-gnu" 2>&1 || true
ls "$PREFIX/lib/rustlib/x86_64-unknown-linux-gnu/lib" 2>/dev/null | head -n 5 || true
ls "$PREFIX/bin" 2>&1 || true

echo "== step 5: toolchain sanity =="
"$VENDOR/zig-x86_64-linux-0.17.1/zig" version
"$PREFIX/bin/rustc" --version
"$PREFIX/bin/cargo" --version
echo "TOOLCHAIN_PREP_COMPLETE"
