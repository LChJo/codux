#!/usr/bin/env bash
# T0.2 artifact acquisition: download pinned official artifacts, verify
# integrity BEFORE extraction/execution. Everything stays inside poc-linux/.
set -eu
POC=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
cd "$POC"
mkdir -p vendor evidence
exec > >(tee evidence/fetch-artifacts.log) 2>&1
G=https://release.files.ghostty.org/libghostty-vt/1.0.2
PUBKEY="RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV"

echo "=== openssl availability ==="
openssl version

echo "=== 1. Ghostty SHA256SUMS + minisign ==="
curl -fsSL --max-time 60 "$G/SHA256SUMS" -o vendor/SHA256SUMS
curl -fsSL --max-time 60 "$G/SHA256SUMS.minisig" -o vendor/SHA256SUMS.minisig
cat vendor/SHA256SUMS
if python3 verify_minisign.py "$PUBKEY" vendor/SHA256SUMS.minisig vendor/SHA256SUMS \
     > evidence/minisign-sha256sums.log 2>&1; then
  cat evidence/minisign-sha256sums.log
else
  echo "WARNING: minisign verification did not pass; see evidence/minisign-sha256sums.log"
  cat evidence/minisign-sha256sums.log
  exit 1
fi

echo "=== 2. Ghostty source + offline deps tarballs ==="
for f in libghostty-vt-1.0.2.tar.gz libghostty-vt-1.0.2-deps.tar.gz; do
  t0=$(date +%s)
  curl -fsSL --max-time 600 "$G/$f" -o "vendor/$f"
  t1=$(date +%s)
  echo "$f downloaded in $((t1-t0))s size=$(stat -c%s "vendor/$f")"
done
(cd vendor && sha256sum --ignore-missing -c SHA256SUMS)

echo "=== 3. Zig 0.17.1 (official index sha256) ==="
ZIG_URL=https://ziglang.org/download/0.17.1/zig-x86_64-linux-0.17.1.tar.xz
ZIG_SHA=3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a
t0=$(date +%s)
curl -fsSL --max-time 900 "$ZIG_URL" -o vendor/zig-x86_64-linux-0.17.1.tar.xz
t1=$(date +%s)
echo "zig downloaded in $((t1-t0))s"
echo "$ZIG_SHA  vendor/zig-x86_64-linux-0.17.1.tar.xz" | sha256sum -c -

echo "=== 4. Rust 1.97.0 components (official channel manifest sha256) ==="
declare -A RSHA=(
  [rustc]=0a8787303c88b018af61b5c53a0c7024d516d175e623eeab35a35eab11dbcad0
  [rust-std]=0c43618128a7a6b96b0b04c04cf7b28dd52fb0991a74c9615fbd1a684ff88712
  [cargo]=5c5bc94af02797b699bb7d4e85b356192eab9fb50376053a1e6edf509fcf7129
)
for c in rustc rust-std cargo; do
  f="$c-1.97.0-x86_64-unknown-linux-gnu.tar.xz"
  t0=$(date +%s)
  curl -fsSL --max-time 900 "https://static.rust-lang.org/dist/2026-07-09/$f" -o "vendor/$f"
  t1=$(date +%s)
  echo "$c downloaded in $((t1-t0))s"
  echo "${RSHA[$c]}  vendor/$f" | sha256sum -c -
done

echo "=== 5. Extract (post-verification only) ==="
t0=$(date +%s)
tar -xJf vendor/zig-x86_64-linux-0.17.1.tar.xz -C vendor
t1=$(date +%s); echo "zig extract $((t1-t0))s"
mkdir -p vendor/rust-1.97.0
for c in rustc rust-std cargo; do
  tar -xJf "vendor/$c-1.97.0-x86_64-unknown-linux-gnu.tar.xz" -C vendor
  # merge component prefix into a single toolchain prefix
  cp -a "vendor/$c-1.97.0-x86_64-unknown-linux-gnu/$c/." vendor/rust-1.97.0/
done
t1=$(date +%s); echo "rust extract+merge $((t1-t0))s"

echo "=== 6. Toolchain sanity (no execution of ghostty code yet) ==="
vendor/zig-x86_64-linux-0.17.1/zig version
vendor/rust-1.97.0/bin/rustc --version
vendor/rust-1.97.0/bin/cargo --version
echo "=== ALL ARTIFACTS VERIFIED ==="
