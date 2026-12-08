"""Serial Windows offline supplementary benchmark; only numeric records are persisted."""
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

import psutil

ROOT = Path.cwd()
EXE = ROOT / "target/release/examples/t43_performance.exe"
DLL = EXE.with_name("ghostty-vt.dll")
SHA = "ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6"
CORPUS = [
    ("crates/codux-terminal-core/tests/fixtures/t26/powershell-marker.ans", "069f04d47e6491f325410da76ed614ff7f2e9cc59fed8ff52f647ea56b6643e2"),
    ("crates/codux-terminal-core/tests/fixtures/t26/powershell-resize.ans", "291a8c458ed7779ee57f630922e7fcba882477d164bc58e12e55b9314a087913"),
    ("target/t36-product-split-eef6f4d9-993c-4e41-ab46-9f9dde7e7a0d/capture/terminal-gpui-term-42afbfe5-cb24-4c91-93ab-3c9b0f2dbe4b-351c27c3-68f3-442e-baa3-43f334d69114.ans", "d9ab1553d4c5719e066d8fb2cb066a0716c2116d5bac3a19889c6fc82bbe1cac"),
]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def plan(repeats):
    for profile in ("long", "equal"):
        for n in (1, 10, 100):
            loops = {1: 40960, 10: 512, 100: 128}[n] if profile == "long" else 32
            snapshots = {1: 100, 10: 100, 100: 20}[n]
            for repeat in range(1, repeats + 1):
                order = ("alacritty", "ghostty") if repeat % 2 else ("ghostty", "alacritty")
                for backend in order:
                    yield (profile, n, repeat, backend, 500, loops, snapshots)


def equal_rows(rows):
    if not rows or len(set(rows)) != 1:
        raise ValueError("history depth not uniform")
    return rows[0]


def image_budget_ok(count, available):
    # Reserve 3 GB for other processes and twice the theoretical pixel budget.
    return available >= 3_000_000_000 + 40_000_000 * count


def background():
    return {"available_bytes": psutil.virtual_memory().available,
            "cpu_percent": psutil.cpu_percent(interval=.25)}


def run_core(work, write, profile, n, repeat, backend, cap, loops, snapshots):
    argv = [str(EXE), backend, str(n), "--measure", str(cap), str(loops), str(snapshots),
            *[path for path, _ in CORPUS]]
    before = background()
    p = subprocess.run(argv, capture_output=True, text=True, timeout=300)
    label = f"{profile}-{n}-{repeat}-{backend}"
    row = dict(profile=profile, repeat=repeat, exit_code=p.returncode, command=argv,
               background_before=before, background_after=background())
    (work / (label + ".exit")).write_text(str(p.returncode))
    if p.returncode == 0:
        row.update(json.loads(p.stdout))
    else:
        row.update(error="benchmark failed; see diagnostic log")
        (work / (label + ".log")).write_text(p.stderr, encoding="utf-8")
    (work / (label + ".json")).write_text(json.dumps(row), encoding="utf-8")
    write(row)
    print(label, p.returncode, row.get("throughput_seconds"), flush=True)
    time.sleep(.5)
    if p.returncode:
        raise SystemExit(p.returncode)
    return row


def main():
    work = Path(sys.argv[1]).resolve(strict=True)
    assert work.is_relative_to(ROOT / "target")
    assert sha(DLL) == SHA
    for path, digest in CORPUS:
        assert sha(ROOT / path) == digest, path
    with (work / "core.jsonl").open("x", encoding="utf-8") as f:
        def write(row):
            f.write(json.dumps(row, separators=(",", ":")) + "\n")
            f.flush()
        write({"metadata": {"platform": platform.platform(), "cpu": platform.processor(),
               "logical_cpus": os.cpu_count(), "physical_memory": psutil.virtual_memory().total,
               "background": background(), "dll_sha256": sha(DLL), "exe_sha256": sha(EXE),
               "corpus": [{"path": path, "sha256": digest, "bytes": (ROOT/path).stat().st_size}
                          for path, digest in CORPUS]}})
        try:
            pilot = run_core(work, write, "pilot", 1, 0, "ghostty", 500, 32, 20)
            match = equal_rows(pilot["retained_history_rows"])
            for profile, n, repeat, backend, cap, loops, snapshots in plan(5):
                if profile == "equal" and backend == "alacritty":
                    cap = match
                row = run_core(work, write, profile, n, repeat, backend, cap, loops, snapshots)
                if profile == "equal":
                    assert equal_rows(row["retained_history_rows"]) == match
        finally:
            write({"dll_after_sha256": sha(DLL)})
            assert sha(DLL) == SHA


if __name__ == "__main__":
    main()
