"""Run only the opt-in Windows hosted-pane test in an isolated environment."""
import ctypes
import codecs
from ctypes import wintypes
import datetime
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
import uuid
import winreg


EXPECTED_CHECKS = {
    "reattach baseline BASE",
    "reattach baseline GAP",
    "reattach baseline LIVE",
    "reattach baseline remains unique after live",
    "reattach live",
    "reattach same shell nonce",
    "rebind live",
    "rebind same shell nonce",
    "no duplicate baseline",
    "same viewport owner after rebind/reattach",
    "separate PTY output isolated",
    "rebind must recover disconnected output",
    "rebind boundary once",
    "real PTY alternate screen reattach",
    "historical query from real PTY does not write input",
    "rebind retains existing scrollback",
    "rebind restores reading anchor",
    "old alternate pane rebind",
    "old alternate replay does not write input",
    "old full-buffer markers once after live",
    "hidden primary returns to normal after offline",
    "rejected baseline visible and untouched",
    "retry preserves hidden reading anchor",
    "retry full-buffer markers once",
    "retry same shell screen engine viewport",
    "retry historical replay does not write input",
    "retry new pane reattach baseline once and no PTY replay input",
    "retry no leak and preference retained",
}


def processes():
    """Observe parent links without WMI or a desktop-wide process kill."""
    class Entry(ctypes.Structure):
        _fields_ = [
            ("size", wintypes.DWORD), ("usage", wintypes.DWORD),
            ("pid", wintypes.DWORD), ("heap", ctypes.c_size_t),
            ("module", wintypes.DWORD), ("threads", wintypes.DWORD),
            ("parent", wintypes.DWORD), ("priority", wintypes.LONG),
            ("flags", wintypes.DWORD), ("name", wintypes.WCHAR * 260),
        ]

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(Entry)]
    kernel.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(Entry)]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = kernel.CreateToolhelp32Snapshot(2, 0)
    if handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    result = {}
    try:
        entry = Entry()
        entry.size = ctypes.sizeof(entry)
        if not kernel.Process32FirstW(handle, ctypes.byref(entry)):
            raise ctypes.WinError(ctypes.get_last_error())
        while True:
            result[entry.pid] = (entry.parent, entry.name)
            if not kernel.Process32NextW(handle, ctypes.byref(entry)):
                if ctypes.get_last_error() != 18:  # ERROR_NO_MORE_FILES
                    raise ctypes.WinError(ctypes.get_last_error())
                return result
    finally:
        kernel.CloseHandle(handle)


def observe_tree(snapshot, root_pid, owned, preexisting):
    # A live chain from the freshly launched root is required to add a PID.
    tree = {root_pid}
    while True:
        descendants = {
            pid for pid, (parent, _) in snapshot.items()
            if parent in tree and preexisting.get(pid) != snapshot[pid]
        }
        expanded = tree | descendants
        if expanded == tree:
            break
        tree = expanded
    for pid in tree:
        if pid in snapshot:
            owned[pid] = snapshot[pid]
    return tree


def check_smoke_trace(trace, complete=False):
    if re.search(r"smoke isolation violation|iroh_lan_mdns enabled|dns\.iroh\.link", trace):
        raise RuntimeError("isolation log violation")
    relevant = [line for line in trace.splitlines() if line.startswith((
        "smoke endpoint bound=", "smoke candidate addresses=", "smoke dial alpn=",
        "smoke handshake remote=",
    ))]
    for line in relevant:
        addresses = re.findall(r"(?<![0-9.])(?:\d{1,3}\.){3}\d{1,3}(?=:)", line)
        if not addresses or any(address != "127.0.0.1" for address in addresses):
            raise RuntimeError(f"non-loopback or missing smoke address: {line}")
        if line.startswith("smoke endpoint bound=") and "discovery=0 relay=disabled" not in line:
            raise RuntimeError(f"missing isolation proof: {line}")
    if complete:
        for prefix in ("smoke endpoint bound=", "smoke candidate addresses=", "smoke dial alpn=", "smoke handshake remote="):
            if not any(line.startswith(prefix) for line in relevant):
                raise RuntimeError(f"missing smoke trace: {prefix}")


def retention_attempts(root, diagnostic, trace):
    """Independent wire oracle; keep request generations and transfer coordinates distinct."""
    generation = diagnostic["generation"]
    by_request = {}
    for line in (root / "retention-wire.jsonl").read_text(encoding="utf-8").splitlines():
        record = json.loads(line)
        payload = record["payload"]
        if (record["sessionId"] == "t36-hosted-other" and payload.get("requestId")
                and payload["bufferEnd"] >= generation["buffer_end"]):
            by_request.setdefault(payload["requestId"], []).append(payload)
    attempts = []
    for request, chunks in by_request.items():
        chunks.sort(key=lambda item: item.get("chunkIndex", 0))
        first = chunks[0]
        data = "".join(item["data"] for item in chunks)
        if len(chunks) != first.get("chunkCount", 1) or not first.get("screenData"):
            raise ValueError("incomplete retention baseline")
        offset = first["startOffset"]
        for index, chunk in enumerate(chunks):
            if chunk["offset"] != offset or chunk.get("chunkIndex", 0) != index:
                raise ValueError("non-contiguous transfer")
            offset += len(chunk["data"])
        ack_lines = [line for line in trace.splitlines()
                     if line.startswith(f"retention ack generation={request} ")]
        refusals = [line for line in trace.splitlines()
                    if line == f"retention refusal generation={request} scope=screen"]
        proof = first.get("historyProof", {})
        if refusals:
            # A screen-only response is rejected before application to a
            # retained pane. There must be no model acknowledgement for it.
            if (len(refusals) != 1 or ack_lines or diagnostic["accepted"]
                    or diagnostic["outcome"] != "rejected-unchanged"
                    or proof.get("historyScope") != "screen" or proof.get("requestId") != request
                    or data or first["bufferLength"] != 0 or len(chunks) != 1):
                raise ValueError("invalid screen-only refusal")
        elif len(ack_lines) != 1:
            raise ValueError(f"missing/repeated application acknowledgement {request}")
        if diagnostic["accepted"]:
            scope = proof.get("historyScope")
            grid = scope.get("retained") if isinstance(scope, dict) else None
            expected = (root / "retention-host-primary.txt").read_bytes().decode("utf-8")
            if (diagnostic["case"] != "alt" or diagnostic["outcome"] != "verified-primary-and-alternate"
                    or not grid or not grid.get("alternate") or grid.get("generation", 0) <= 0
                    or not data or data != expected or data.count("T36-RET-GAP")
                    or first["bufferLength"] != len(data) or first["startOffset"] != 0
                    or proof.get("lineLimitTruncated") is not False
                    or proof.get("charLimitTruncated") is not False
                    or not first["screenData"].startswith("\x1b[?1049h")
                    or not diagnostic["primary_unchanged"] or not diagnostic["no_reply"]
                    or any(chunk["historyProof"] != proof for chunk in chunks)):
                raise ValueError("unexpected alternate-screen history transfer")
            def read(name):
                return json.loads((root / name).read_bytes())
            if read("retention-primary-before.json") != read("retention-primary-after.json"):
                raise ValueError("retained hidden history changed")
            host = read("retention-host-final.json")
            client = read("retention-bottom-after.json")
            for field in ("cells", "inputMode", "wrappedRows", "rows", "cols"):
                if host[field] != client[field]:
                    raise ValueError(f"alternate grid mismatch in {field}")
        attempts.append({
            "requestId": request, "chunks": len(chunks), "dataChars": len(data),
            "screenDataChars": len(first["screenData"]),
            "wrapped_rows": first.get("screenWrappedRows"),
            "offset": first["startOffset"], "hasPrevious": first["hasPrevious"],
            "truncated": first["truncated"], "bufferLength": first["bufferLength"],
            "bufferEnd": first["bufferEnd"], "outputSeq": first["outputSeq"],
            "repeatRows": data.count("RPT"), "base": data.count("T36-RET-BASE"),
            "ack": ack_lines[0] if ack_lines else None,
            "refused": bool(refusals),
        })
    (root / "retention-attempts.json").write_text(
        json.dumps(attempts, indent=2), encoding="utf-8")
    expected = 1 if diagnostic["accepted"] else 2
    if len(attempts) != expected or any(
        not item["refused"] and ("result=Ok(())" if diagnostic["accepted"] else "result=Err(") not in item["ack"]
        for item in attempts
    ):
        raise ValueError("unexpected recovery attempt count/outcome")
    return attempts


def unicode_fidelity(root):
    """Compare the complete generated CJK sequence at ingress and export."""
    def characters(text):
        return "".join(ch for ch in text if ch in "\u754c\u8a9e\ufffd")

    expected = "".join(characters((root / "project" / name).read_text(encoding="utf-8"))
                       for name in ("ret-seed.txt", "ret-gap.txt"))
    raw_path = root / "raw-pty" / "terminal-t36-hosted-other.ans"
    raw = raw_path.read_bytes()
    whole = raw.decode("utf-8", errors="strict")
    decoder = codecs.getincrementaldecoder("utf-8")(errors="strict")
    pieces = []
    end = 0
    for line in raw_path.with_suffix(".idx").read_text(encoding="utf-8").splitlines():
        _, offset, size = map(int, line.split())
        if offset != end or size <= 0 or offset + size > len(raw):
            raise ValueError("invalid PTY read boundaries")
        end = offset + size
        pieces.append(decoder.decode(raw[offset:end]))
    pieces.append(decoder.decode(b"", final=True))
    ingress = characters(whole)
    wide = characters((root / "retention-host-wide.txt").read_text(encoding="utf-8"))
    tail = characters((root / "retention-host-raw.txt").read_text(encoding="utf-8"))
    capped = characters((root / "retention-host-capped.txt").read_text(encoding="utf-8"))
    result = {
        "raw_bytes": len(raw),
        "read_count": len(pieces) - 1,
        "exact_read_decode": end == len(raw) and "".join(pieces) == whole,
        "counts": {name: {f"U+{ord(ch):04X}": value.count(ch) for ch in "\u754c\u8a9e\ufffd"}
                   for name, value in (("expected", expected), ("ingress", ingress),
                                       ("wide", wide), ("tail", tail), ("capped", capped))},
        "exact_ingress": bool(expected) and ingress == expected,
        "exact_wide": wide == expected,
        "tail_suffix": bool(tail) and expected.endswith(tail),
        "capped_suffix": bool(capped) and expected.endswith(capped),
    }
    result["safe"] = all(result[key] for key in ("exact_read_decode", "exact_ingress", "exact_wide", "tail_suffix", "capped_suffix"))
    (root / "unicode-fidelity.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    return result


def main():
    workspace = Path(__file__).resolve().parent.parent
    target = workspace / "target"
    exe = Path(sys.argv[1]).resolve(strict=True)
    if not exe.is_relative_to(target) or exe.suffix != ".exe":
        raise ValueError("expected a desktop test binary under target")
    system = Path(os.environ["SystemRoot"])
    system32 = system / "System32"
    cmd = system32 / "cmd.exe"
    # reg.exe reports missing values in the system UI language. Only the
    # Windows "not found" result proves absence; propagate all other errors.
    for hive in (winreg.HKEY_CURRENT_USER, winreg.HKEY_LOCAL_MACHINE):
        try:
            with winreg.OpenKey(hive, r"Software\Microsoft\Command Processor",
                                access=winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as key:
                winreg.QueryValueEx(key, "AutoRun")
        except FileNotFoundError:
            continue
        raise RuntimeError("cmd AutoRun is present; skipping the isolated PTY fixture")
    retention = sys.argv[2] if len(sys.argv) == 3 else None
    if retention not in (None, "line", "unicode", "alt"):
        raise ValueError("unknown retention fixture")
    root = target / f"t36-hosted-{uuid.uuid4()}"
    root.mkdir()
    print(f"fixture={root}", flush=True)
    env = {
        "SystemRoot": str(system), "WINDIR": str(system), "SystemDrive": system.drive,
        "COMSPEC": str(cmd), "PATH": str(system32), "OS": "Windows_NT",
        "PATHEXT": ".COM;.EXE;.BAT;.CMD", "USERNAME": "T36",
        "PROCESSOR_ARCHITECTURE": "AMD64",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": str(root / "empty-gitconfig"),
        "GIT_TERMINAL_PROMPT": "0", "CODUX_IROH_DISABLE_LAN_MDNS": "1",
        "CODUX_T36_HOSTED_ROOT": str(root),
    }
    for key, name in {
        "HOME": "home", "USERPROFILE": "home", "APPDATA": "appdata",
        "LOCALAPPDATA": "localappdata", "TEMP": "tmp", "TMP": "tmp",
        "ProgramData": "programdata", "ALLUSERSPROFILE": "programdata",
        "PUBLIC": "public",
    }.items():
        path = root / name
        path.mkdir(exist_ok=True)
        env[key] = str(path)
    if retention:
        env["CODUX_T36_RETENTION"] = retention
    # Capture only this fresh synthetic fixture's PTY ingress and read boundaries.
    capture_dir = root / "raw-pty"
    capture_dir.mkdir()
    env["CODUX_TERMINAL_CAPTURE"] = str(capture_dir)
    (root / "empty-gitconfig").touch()
    command = [str(exe), "--exact", "app::vt_hosted_loopback::hosted_loopback_reconnect", "--nocapture"]
    samples = 0
    sockets = 0
    unsafe = False
    with (root / "run.log").open("wb") as run, (root / "network.log").open("w", encoding="utf-8") as net:
        def emit(message):
            print(message, file=net, flush=True)

        emit(f"command={command!r}; env={env!r}")
        # Exclude preexisting orphans with a recycled parent PID; they are not
        # owned by the fixture and must never affect its observation/cleanup.
        preexisting = processes()
        child = subprocess.Popen(command, env=env, cwd=root, stdout=run, stderr=subprocess.STDOUT)
        owned = {}
        emit(f"pid={child.pid}")
        deadline = time.monotonic() + (220 if retention else 100)
        try:
            while child.poll() is None:
                tree = observe_tree(processes(), child.pid, owned, preexisting)
                result = subprocess.run([str(system32 / "netstat.exe"), "-ano"],
                                        capture_output=True, text=True, errors="replace",
                                        timeout=5, creationflags=subprocess.CREATE_NO_WINDOW)
                if result.returncode:
                    raise RuntimeError("netstat failed")
                samples += 1
                for row in result.stdout.splitlines():
                    fields = row.split()
                    if fields and fields[0] in ("TCP", "UDP") and fields[-1].isdigit() and int(fields[-1]) in tree:
                        sockets += 1
                        emit(f"{datetime.datetime.now().isoformat()} {row}")
                        if not fields[1].startswith("127.0.0.1:") or (
                            fields[0] == "TCP" and not fields[2].startswith("127.0.0.1:")
                        ):
                            raise RuntimeError("non-loopback socket")
                trace = (root / "run.log").read_bytes().decode("utf-8", errors="replace")
                check_smoke_trace(trace)
                if time.monotonic() > deadline:
                    raise RuntimeError("fixture timed out")
                time.sleep(0.05)
        except BaseException as error:
            unsafe = True
            emit(f"STOP {error!r}")
        finally:
            if child.poll() is None:
                # Only the process tree created by this launcher is owned here.
                stopped = subprocess.run([str(system32 / "taskkill.exe"), "/PID", str(child.pid), "/T", "/F"],
                                         capture_output=True, text=True, errors="replace")
                emit(f"stop={stopped.returncode}: {stopped.stdout} {stopped.stderr}")
            code = child.wait(timeout=10)
            emit(f"observed fixture process links={owned!r}")
            # Wait briefly for ConPTY's own console process to exit. Never kill
            # a PID after the root has exited: it may have been reused.
            remaining = {}
            try:
                cleanup_deadline = time.monotonic() + 5
                while True:
                    snapshot = processes()
                    remaining = {pid: link for pid, link in owned.items() if snapshot.get(pid) == link}
                    if not remaining or time.monotonic() >= cleanup_deadline:
                        break
                    time.sleep(0.1)
                if remaining:
                    unsafe = True
            except OSError as error:
                unsafe = True
                emit(f"cleanup observation failed={error!r}")
            emit(f"cleanup remaining observed links={remaining!r}")
            emit(f"EXIT_CODE={code}; samples={samples}; socket_rows={sockets}; unsafe={unsafe}")
    print((root / "network.log").read_text(encoding="utf-8"))
    output = (root / "run.log").read_bytes().decode("utf-8", errors="replace")
    print(output)
    try:
        check_smoke_trace(output, complete=True)
    except RuntimeError as error:
        print(f"network verification failed: {error}")
        return 1
    if unsafe or samples == 0 or sockets == 0 or "running 1 test" not in output:
        return 1
    try:
        checks = json.loads((root / "checks.json").read_text(encoding="utf-8"))
        if len(checks) != len(EXPECTED_CHECKS) or {name for name, _ in checks} != EXPECTED_CHECKS:
            raise ValueError("incomplete assertion record")
    except (OSError, ValueError, TypeError) as error:
        print(f"DRIVER_EXIT_CODE=101; missing/incomplete acceptance checks: {error}")
        return 101
    failed = [name for name, passed in checks if passed is not True]
    if retention:
        try:
            diagnostic = json.loads((root / "retention.json").read_text(encoding="utf-8"))
            if diagnostic["case"] != retention or diagnostic["fixture_ok"] is not True:
                raise ValueError("retention fixture did not reach its independent oracle")
            attempts = retention_attempts(root, diagnostic, output)
            print(f"retention attempts={len(attempts)} outcome={diagnostic['outcome']}")
            if diagnostic["safe"] is not True:
                failed.append("retention history continuity")
            if retention == "unicode" and not unicode_fidelity(root)["safe"]:
                failed.append("Unicode generated/ingress/export character fidelity")
        except (OSError, ValueError, KeyError, TypeError) as error:
            print(f"DRIVER_EXIT_CODE=102; retention fixture incomplete: {error}")
            return 102
    print(f"DRIVER_EXIT_CODE={101 if failed else code}; failed={failed}; child={code}")
    return 101 if failed else code


if __name__ == "__main__":
    sys.exit(main())
