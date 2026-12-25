"""Exercise Codux's native GPUI window and authenticated loopback with fresh user data.
Run after cargo test --locked -p codux --bin codux --features smoke-loopback --no-run.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import winreg


def main():
    target = Path(__file__).resolve().parents[1] / "target"
    exe = Path(sys.argv[1]).resolve(strict=True)
    if not exe.is_relative_to(target) or exe.suffix != ".exe" or not exe.name.startswith(("codux-", "codux_runtime-")):
        raise ValueError("Expected a Codux test executable under target")
    system = Path(os.environ["SystemRoot"])
    # The fixture opens an actual cmd.exe PTY. Never run a user AutoRun hook.
    for hive in (winreg.HKEY_CURRENT_USER, winreg.HKEY_LOCAL_MACHINE):
        try:
            with winreg.OpenKey(hive, r"Software\Microsoft\Command Processor",
                                access=winreg.KEY_READ | winreg.KEY_WOW64_64KEY) as key:
                if winreg.QueryValueEx(key, "AutoRun")[0]:
                    raise RuntimeError("A command processor AutoRun hook would run in the fixture")
        except FileNotFoundError:
            pass
    mode = sys.argv[2] if len(sys.argv) >= 3 else "switch"
    test = {
        "desktop": "app::machine_smoke::paired_window_switch",
        "desktop-password": "app::machine_smoke::paired_window_switch",
        "desktop-mac": "app::machine_smoke::paired_window_switch",
        "switch": "app::machine_smoke::paired_window_switch",
        "streams": "app::machine_smoke::shared_terminal_windows",
        "agent": None,
        "stdio": "runtime_state::machine::loopback::paired_host_reuses_its_stdio_agent_for_workspace_and_terminal",
    }[mode]
    with tempfile.TemporaryDirectory(prefix="codux-machine-smoke-", dir=target, ignore_cleanup_errors=True) as tmp:
        root = Path(tmp)
        env = {
            "SystemRoot": str(system), "WINDIR": str(system), "SystemDrive": system.drive,
            "COMSPEC": str(system / "System32" / "cmd.exe"), "PATH": str(system / "System32"),
            "OS": "Windows_NT", "PATHEXT": ".COM;.EXE;.BAT;.CMD", "USERNAME": "CoduxFixture",
            "PROCESSOR_ARCHITECTURE": "AMD64", "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": str(root / "gitconfig"), "GIT_TERMINAL_PROMPT": "0",
            "CODUX_IROH_DISABLE_LAN_MDNS": "1", "CODUX_MACHINE_SMOKE_ROOT": tmp,
            "RUST_BACKTRACE": "1",
        }
        for key in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP",
                    "ProgramData", "ALLUSERSPROFILE", "PUBLIC"):
            path = root / key.lower()
            path.mkdir(exist_ok=True)
            env[key] = str(path)
        if mode == "stdio":
            agent = Path(sys.argv[3]).resolve(strict=True)
            if not agent.is_relative_to(target) or agent.name != "codux-agent.exe":
                raise ValueError("Expected a locally built Codux stdio agent")
            env["CODUX_TEST_STDIO_AGENT"] = str(agent)
        if mode in ("stdio", "agent"):
            git = shutil.which("git.exe")
            if not git:
                raise RuntimeError("The worktree fixtures require Git for Windows")
            env["PATH"] += os.pathsep + str(Path(git).resolve().parent)
        if mode == "agent":
            if exe.name != "codux-agent.exe":
                raise ValueError("Expected codux-agent.exe built with --features smoke-loopback")
            for kind in ("pty", "transport", "serve"):
                result = subprocess.run([str(exe), "smoke", kind], cwd=root, env=env,
                                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                        creationflags=subprocess.CREATE_NO_WINDOW, timeout=100)
                output = result.stdout.decode("utf-8", errors="replace")
                if result.returncode or f"codux-agent-{kind}-ok" not in output:
                    print(output)
                    raise SystemExit(result.returncode or 1)
                print(f"MACHINE_SMOKE_OK headless agent {kind}")
            return
        if mode in ("desktop", "desktop-password", "desktop-mac"):
            if mode in ("desktop-password", "desktop-mac"):
                env["CODUX_TEST_DESKTOP_PASSWORD"] = "1"
            media = root / "media"
            media.mkdir()
            if mode == "desktop-mac":
                (media / "mac").touch()
            else:
                fixture = Path(sys.argv[3]).resolve(strict=True)
                web = Path(sys.argv[4]).resolve(strict=True)
                if fixture.name != "codux-managed-host-test.exe" or not (web / "codux.js").is_file():
                    raise ValueError("Expected offline fixture and patched Web directory")
                shutil.copy2(fixture, media / fixture.name)
                shutil.copytree(web, media / "Web", ignore=shutil.ignore_patterns("source.zip"))
            env["WEBVIEW2_USER_DATA_FOLDER"] = str(root / "view-data")
            subprocess.run([
                "ffmpeg", "-nostdin", "-loglevel", "error", "-f", "lavfi",
                "-i", "testsrc2=size=320x180:rate=15", "-frames:v", "1",
                "-pix_fmt", "yuv420p", "-c:v", "libx264", "-profile:v", "baseline",
                "-tune", "zerolatency", "-f", "h264", str(media / "frame.h264"),
            ], check=True, creationflags=subprocess.CREATE_NO_WINDOW)
        args = [str(exe), "--exact", test,
                "--ignored", "--nocapture", "--test-threads=1"]
        result = subprocess.run(args, cwd=root, env=env, timeout=100,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                creationflags=subprocess.CREATE_NO_WINDOW)
        output = result.stdout.decode("utf-8", errors="replace")
        if (result.returncode or "MACHINE_SMOKE_OK" not in output
                or mode in ("desktop", "desktop-password", "desktop-mac") and "DESKTOP_CHART_OK" not in output
                or mode in ("desktop-password", "desktop-mac") and "DESKTOP_PASSWORD_OK" not in output):
            print(output)
            raise SystemExit(result.returncode or 1)
        if mode in ("desktop", "desktop-password", "desktop-mac"):
            for line in output.splitlines():
                if "DESKTOP_CHART_OK" in line or "H264 first frame" in line or "DESKTOP_PASSWORD_OK" in line:
                    print(line)
        print(next(line for line in output.splitlines() if "MACHINE_SMOKE_OK" in line))


if __name__ == "__main__":
    main()
