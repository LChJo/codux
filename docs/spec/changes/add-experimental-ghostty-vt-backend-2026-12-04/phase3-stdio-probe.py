"""Isolated Windows agent runtime-stdio lifecycle regression (no network)."""
import base64
import json
import os
from pathlib import Path
import queue
import subprocess
import tempfile
import threading
import time
import uuid

root = Path(tempfile.gettempdir()) / ("codux-t36-stdio-" + uuid.uuid4().hex)
root.mkdir()
home = root / "home"
home.mkdir()
env = dict(os.environ)
for key in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP"):
    value = home if key in ("HOME", "USERPROFILE") else root / key.lower()
    value.mkdir(exist_ok=True)
    env[key] = str(value)
env["CODUX_AGENT_DATA_DIR"] = str(root / "agent")
messages = queue.Queue()
terminal_id = "t36-" + uuid.uuid4().hex
output = bytearray()

with (root / "stderr.log").open("w", encoding="utf-8") as stderr:
    proc = subprocess.Popen(
        [str(Path("target/debug/codux-agent.exe").resolve()), "runtime-stdio"],
        cwd=root, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        stderr=stderr, text=True, encoding="utf-8",
    )

    def reader():
        for line in proc.stdout:
            messages.put(json.loads(line))
        messages.put(None)

    threading.Thread(target=reader, daemon=True).start()

    def receive(predicate, timeout=12):
        deadline = time.monotonic() + timeout
        while True:
            frame = messages.get(timeout=max(0.01, deadline - time.monotonic()))
            assert frame is not None, "unexpected stdio EOF"
            if frame.get("method") == "terminal.output":
                params = frame["params"]
                if params["sessionId"] == terminal_id:
                    output.extend(base64.b64decode(params["bytes"]))
            if predicate(frame):
                return frame
            if time.monotonic() >= deadline:
                raise TimeoutError("expected stdio frame not received")

    def request(i, method, params):
        proc.stdin.write(json.dumps(dict(kind="request", id=i, method=method, params=params)) + "\n")
        proc.stdin.flush()
        frame = receive(lambda f: f.get("id") == i)
        assert frame["kind"] == "response", frame
        return frame["result"]

    try:
        hello = receive(lambda f: f["kind"] == "hello")
        assert hello["protocolVersion"] == 3 and "terminal" in hello["capabilities"]
        print("HELLO", hello["platform"], hello["protocolVersion"])
        config = dict(terminalId=terminal_id, cwd=str(root), shell="cmd.exe",
                      runtimeTarget=dict(kind="local"), sessionKey=terminal_id,
                      cols=80, rows=24, vtBackend="ghostty")
        first = request(1, "terminal.create", config)
        assert first["id"] == terminal_id and first["isRunning"]
        marker = b"CODUX_T36_STDIO_OUTPUT"
        request(2, "terminal.input", dict(sessionId=terminal_id,
            bytes=base64.b64encode(b"echo " + marker + b"\r").decode()))
        if output.count(marker) < 2:
            receive(lambda f: output.count(marker) >= 2)
        print("OUTPUT", marker.decode(), "observed twice (echo and result)")
        config["vtBackend"] = "alacritty"
        second = request(3, "terminal.create", config)
        assert second["id"] == first["id"] and second["createdAt"] == first["createdAt"]
        listed = request(4, "terminal.list", {})
        assert len(listed) == 1 and listed[0]["id"] == terminal_id and listed[0]["isRunning"]
        print("REUSE", terminal_id, first["createdAt"])
        request(5, "terminal.close", dict(sessionId=terminal_id))
        print("CLOSE confirmed")
    finally:
        proc.stdin.close()
        try:
            code = proc.wait(timeout=15)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
            raise
        print("AGENT_EXIT", code, "fixture", root)
    assert code == 0
