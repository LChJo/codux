#!/usr/bin/env bash
# T0.2 source verification: fetch official metadata (versions + checksums) for
# every artifact the PoC may execute. Downloads land in the isolated PoC dir.
set -eu
POC=/mnt/i/AI/codux/docs/spec/changes/add-experimental-ghostty-vt-backend-2026-12-04/poc-linux
cd "$POC"
mkdir -p evidence vendor
UA="codux-t02-linux-poc (research; contact: local)"

echo "=== crates.io: ghostty-vt-rs-sys 0.3.1 ==="
curl -fsSL -A "$UA" --max-time 30 \
  "https://crates.io/api/v1/crates/ghostty-vt-rs-sys/0.3.1" \
  -o evidence/crates-ghostty-vt-rs-sys-0.3.1.json
python3 - <<'PY'
import json
d = json.load(open("evidence/crates-ghostty-vt-rs-sys-0.3.1.json"))
v = d["version"]
print("num:", v["num"], "| created:", v["created_at"], "| yanked:", v["yanked"])
print("checksum:", v["checksum"])
print("dl_path:", v["dl_path"])
print("crate_size:", v.get("crate_size"))
PY

echo "=== GitHub: ghostty vt-1.0.2 release assets ==="
curl -fsSL -A "$UA" --max-time 30 \
  "https://api.github.com/repos/ghostty-org/ghostty/releases/tags/vt-1.0.2" \
  -o evidence/github-vt-1.0.2-release.json
python3 - <<'PY'
import json
d = json.load(open("evidence/github-vt-1.0.2-release.json"))
print("tag:", d["tag_name"], "| published:", d["published_at"], "| target:", d["target_commitish"])
for a in d["assets"]:
    print(f'{a["name"]}  size={a["size"]}  dl={a["browser_download_url"]}')
PY

echo "=== Zig download index ==="
curl -fsSL --max-time 60 "https://ziglang.org/download/index.json" -o evidence/zig-index.json
python3 - <<'PY'
import json
d = json.load(open("evidence/zig-index.json"))
print("versions:", ", ".join(list(d.keys())[:12]))
for ver in d:
    if ver.startswith("0.17"):
        t = d[ver].get("x86_64-linux", {})
        print(ver, "x86_64-linux:", t.get("tarball"), "sha256:", t.get("shasum"), "size:", t.get("size"))
PY

echo "=== Rust 1.97.0 channel manifest ==="
curl -fsSL --max-time 60 "https://static.rust-lang.org/dist/channel-rust-1.97.0.toml" -o evidence/channel-rust-1.97.0.toml
python3 - <<'PY'
import re
txt = open("evidence/channel-rust-1.97.0.toml").read()
print("manifest date:", re.search(r'date = "([^"]+)"', txt).group(1))
# extract x86_64-unknown-linux-gnu entries for rustc, rust-std, cargo
for pkg in ("rustc", "rust-std", "cargo"):
    sec = re.search(r'\[pkg\.' + pkg + r'\.target\.x86_64-unknown-linux-gnu\]\n(.*?)(?=\n\[|\Z)', txt, re.S)
    if sec:
        body = sec.group(1)
        avail = re.search(r'available = (\w+)', body).group(1)
        xz = re.search(r'xz_url = "([^"]+)"', body)
        sha = re.search(r'xz_hash = "([^"]+)"', body)
        print(pkg, "available:", avail, "| xz:", xz.group(1) if xz else None, "| sha256:", sha.group(1) if sha else None)
PY
echo "=== DONE ==="
