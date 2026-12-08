import json
import os
from pathlib import Path
import subprocess
import sys
import time

from u10_supplement_run import background, sha, DLL, SHA

root = Path.cwd()
work = Path(sys.argv[1]).resolve(strict=True)
assert work.is_relative_to(root / "target")
exe = root / "target/debug/deps/codux_runtime_live-c4e42b5c7c7f12eb.exe"
native = exe.with_name("ghostty-vt.dll")
assert sha(native) == sha(DLL) == SHA
npm = Path(os.environ["APPDATA"]) / "npm/node_modules"
claude = npm / "@anthropic-ai/claude-code/node_modules/@anthropic-ai/claude-code-win32-x64/claude.exe"
codex = npm / "@openai/codex/node_modules/@openai/codex-win32-x64/vendor/x86_64-pc-windows-msvc/bin/codex.exe"
assert claude.is_file() and codex.is_file()
isolated = work / "cli-isolated"
isolated.mkdir()
for name in ("home", "appdata", "localappdata", "tmp", "codex", "claude"):
    (isolated/name).mkdir()
env = dict(os.environ, CODUX_T26_EXPECT_GHOSTTY="1", CODUX_T42_CLAUDE_EXE=str(claude),
           CODUX_T42_CODEX_EXE=str(codex), DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1",
           CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", HTTP_PROXY="http://127.0.0.1:9",
           HTTPS_PROXY="http://127.0.0.1:9", ALL_PROXY="http://127.0.0.1:9",
           HOME=str(isolated/"home"), USERPROFILE=str(isolated/"home"),
           APPDATA=str(isolated/"appdata"), LOCALAPPDATA=str(isolated/"localappdata"),
           TEMP=str(isolated/"tmp"), TMP=str(isolated/"tmp"), CODEX_HOME=str(isolated/"codex"),
           CLAUDE_CONFIG_DIR=str(isolated/"claude"))
argv = [str(exe), "t42_windows_installed_cli_help", "--include-ignored", "--nocapture", "--test-threads=1"]
with (work/"cli.jsonl").open("x", encoding="utf-8") as f:
    for repeat in range(1, 6):
        before = background()
        start = time.monotonic()
        p = subprocess.run(argv, env=env, cwd=isolated, capture_output=True, text=True, timeout=90)
        elapsed = time.monotonic()-start
        matches = [line for line in p.stdout.splitlines() if " --help PASS exit=0;" in line]
        row = {"profile":"cli-help-combined", "repeat":repeat, "exit_code":p.returncode,
               "seconds":elapsed, "pass_markers":matches, "command":argv,
               "exe_sha256":sha(exe), "dll_sha256":sha(native), "background_before":before,
               "background_after":background()}
        f.write(json.dumps(row)+"\n"); f.flush()
        (work/f"cli-{repeat}.exit").write_text(str(p.returncode))
        print(repeat, p.returncode, elapsed, len(matches), flush=True)
        if p.returncode or len(matches)!=4:
            break
        time.sleep(.5)
assert sha(native) == sha(DLL) == SHA
