#!/usr/bin/env bash
# T0.2 source verification, part 2: Zig index, Rust manifest, Ghostty release
# assets via non-API endpoints (GitHub API returned 403 for this network).
set -u
POC=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
cd "$POC"
UA="codux-t02-linux-poc (research; contact: local)"

echo "=== GitHub release expanded_assets (HTML) ==="
code=$(curl -sL -A "$UA" --max-time 30 -w '%{http_code}' \
  "https://github.com/ghostty-org/ghostty/releases/expanded_assets/vt-1.0.2" \
  -o evidence/github-vt-1.0.2-assets.html)
echo "http=$code"
grep -oE 'href="[^"]*(vt-1\.0\.2|1\.0\.2)[^"]*"' evidence/github-vt-1.0.2-assets.html | sort -u | head -40

echo "=== Zig download index ==="
curl -fsSL --max-time 60 "https://ziglang.org/download/index.json" -o evidence/zig-index.json
python3 - <<'PY'
import json
d = json.load(open("evidence/zig-index.json"))
print("versions:", ", ".join(list(d.keys())[:12]))
for ver in d:
    if ver.startswith("0.17") or ver == "master":
        t = d[ver].get("x86_64-linux", {})
        print(ver, "x86_64-linux tarball:", t.get("tarball"))
        print("   sha256:", t.get("shasum"), "size:", t.get("size"))
PY

echo "=== Rust 1.97.0 channel manifest ==="
curl -fsSL --max-time 60 "https://static.rust-lang.org/dist/channel-rust-1.97.0.toml" -o evidence/channel-rust-1.97.0.toml
python3 - <<'PY'
import re
txt = open("evidence/channel-rust-1.97.0.toml").read()
m = re.search(r'date = "([^"]+)"', txt)
print("manifest date:", m.group(1) if m else "?")
for pkg in ("rustc", "rust-std", "cargo"):
    sec = re.search(r'\[pkg\.' + pkg + r'\.target\.x86_64-unknown-linux-gnu\]\n(.*?)(?=\n\[|\Z)', txt, re.S)
    if sec:
        body = sec.group(1)
        avail = re.search(r'available = (\w+)', body)
        xz = re.search(r'xz_url = "([^"]+)"', body)
        sha = re.search(r'xz_hash = "([^"]+)"', body)
        print(pkg, "available:", avail.group(1) if avail else "?",
              "| xz:", xz.group(1) if xz else None,
              "| sha256:", sha.group(1) if sha else None)
PY
echo "=== DONE ==="
