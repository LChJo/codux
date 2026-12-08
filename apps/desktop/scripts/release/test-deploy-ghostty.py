"""Exercise a compiled desktop build script in an isolated Cargo profile."""
import ctypes
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import shutil
import uuid
from contextlib import contextmanager

ROOT = Path(__file__).resolve().parents[4]
SOURCE = ROOT / "apps/desktop/resources/ghostty/x64/ghostty-vt.dll"
PIN = "ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6"


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


@contextmanager
def isolated_profile():
    target = (ROOT / "target").resolve()
    profile = target / ("t44-deploy-" + uuid.uuid4().hex)
    profile.mkdir()
    try:
        yield profile
    finally:
        assert profile.resolve().parent == target
        shutil.rmtree(profile)


def main():
    if sys.platform != "win32":
        raise RuntimeError("Windows build-script deployment test requires Windows")
    script = Path(sys.argv[1]).resolve(strict=True)
    with isolated_profile() as profile:
        out = profile / "build" / "codux-test" / "out"
        out.mkdir(parents=True)
        env = dict(os.environ, CARGO_MANIFEST_DIR=str(ROOT / "apps/desktop"),
                   CARGO_CFG_TARGET_OS="windows", CARGO_CFG_TARGET_ARCH="x86_64",
                   OUT_DIR=str(out), TARGET="x86_64-pc-windows-msvc", HOST="x86_64-pc-windows-msvc",
                   CARGO_PKG_VERSION="2.1.5", CARGO_PKG_NAME="codux",
                   CARGO_CFG_TARGET_ENV="msvc", CARGO_PKG_VERSION_MAJOR="2",
                   CARGO_PKG_VERSION_MINOR="1", CARGO_PKG_VERSION_PATCH="5")
        env.pop("CARGO_FEATURE_GHOSTTY_VT", None)
        exe_dll = profile / SOURCE.name
        deps_dll = profile / "deps" / SOURCE.name

        def deploy():
            subprocess.run([str(script)], env=env, check=True, cwd=ROOT / "apps/desktop")

        deploy()
        assert not exe_dll.exists() and not deps_dll.exists(), "feature-off must not deploy"
        env["CARGO_FEATURE_GHOSTTY_VT"] = "1"
        deploy()
        assert digest(exe_dll) == digest(deps_dll) == PIN
        stamp = exe_dll.stat().st_mtime_ns
        deploy()
        assert exe_dll.stat().st_mtime_ns == stamp, "identical unlocked DLL must not be replaced"
        # Keep the actual pinned image mapped while the build script replaces its filename.
        lib = ctypes.WinDLL(str(exe_dll))
        try:
            deploy()
            assert digest(exe_dll) == digest(deps_dll) == PIN
            parked = exe_dll.with_name(exe_dll.name + ".stale-0")
            assert digest(parked) == PIN, "mapped image must be parked"
        finally:
            import _ctypes
            _ctypes.FreeLibrary(lib._handle)
        deploy()
        assert not parked.exists(), "unmapped parked DLL must be swept"
        print("PASS feature-off, deployment, idempotence, mapped replacement, sweep")


if __name__ == "__main__":
    main()
