#!/usr/bin/env bash
# T0.2 environment probe: record the existing WSL guest toolchain state.
# Read-only with respect to the guest system; no installs, no configuration changes.
set -u
echo "=== uname ==="; uname -a
echo "=== os-release ==="; grep -E 'PRETTY_NAME|VERSION_ID' /etc/os-release
echo "=== glibc ==="; ldd --version | head -1
echo "=== tool lookup ==="
for t in cargo rustc rustup zig cc gcc clang curl wget git python3 sha256sum minisign gpg tar xz; do
  p=$(command -v "$t" 2>/dev/null || true)
  if [ -n "$p" ]; then echo "$t: $p"; else echo "$t: MISSING"; fi
done
echo "=== rustup dir ==="; ls -a "$HOME/.rustup" 2>/dev/null
cat "$HOME/.rustup/settings.toml" 2>/dev/null
echo "=== cargo dirs ==="; ls -d "$HOME/.cargo" /usr/local/cargo /opt/rust* 2>/dev/null
echo "=== zig dirs ==="; ls -d "$HOME"/zig* /opt/zig* /usr/local/zig* 2>/dev/null
echo "=== apt rustc/zig policy (read-only) ==="
apt-cache policy rustc cargo zig 2>/dev/null | head -20
echo "=== network: official sources ==="
for u in https://static.rust-lang.org https://github.com https://crates.io/api/v1/crates/ghostty-vt-rs-sys https://release.files.ghostty.org; do
  code=$(curl -s -o /dev/null -w '%{http_code}' --max-time 15 "$u" 2>/dev/null || echo FAIL)
  echo "$u -> $code"
done
echo "=== workspace mount ==="; ls /mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/
echo "=== resources ==="; nproc; free -h | head -2; df -h / /mnt/i | tail -2
