"""Build the bundled Windows user-session provider, with no installation or activation."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import subprocess
import zipfile

HERE = Path(__file__).resolve().parent
REVISION = "f35f2523b973c085f096e1505306072e11428e99"
SOURCE = "https://github.com/LewisOrton/tailremote.git"
MBED_FILE = "mbedtls-3.6.4.tar.bz2"
MBED_HASH = "ec35b18a6c593cf98c3e30db8b98ff93e8940a8c4e690e66b41dfc011d678110"
OVERLAY = {"windows": "windows/host", "web": "web", "tests": "windows/tests"}
OVERLAY_FILES = {
    "windows": ("CoduxEntry.h", "CoduxGrant.h", "CoduxMain.cpp", "CoduxPipe.h", "CoduxUpload.h"),
    "web": ("codux.js",),
    "tests": ("managed_host.cpp", "managed_media.h", "native.cpp", "viewer.test.mjs"),
}
EXE = "CoduxTailRemote.exe"


def overlay():
    # Never publish local build output, IDE metadata or a stray file as source.
    for folder, destination in OVERLAY.items():
        for name in OVERLAY_FILES[folder]:
            relative = folder + "/" + name
            path = HERE / relative
            if path.is_symlink() or not path.is_file() or not path.resolve().is_relative_to(HERE):
                raise ValueError("Invalid overlay file " + relative)
            yield relative, destination + "/" + name


def run(*args, cwd=None, capture=False, env=None):
    result = subprocess.run(
        [os.fspath(a) for a in args],
        cwd=cwd, env=env,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
    )
    if result.stderr:
        sys.stderr.buffer.write(result.stderr)
    if not capture or result.returncode:
        sys.stdout.buffer.write(result.stdout)
        sys.stdout.buffer.flush()
    result.check_returncode()
    if capture:
        return result.stdout.decode("utf-8").strip()


def digest(path: Path) -> str:
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest()


def verify_mbed(path: Path):
    if digest(path) != MBED_HASH:
        raise ValueError("Mbed TLS archive does not match the pinned upstream digest")


def prepare(out: Path, source: str):
    src = out / "upstream-src"
    # Always use a clean tree. Never patch an existing installation or worktree.
    run("git", "clone", "--quiet", "--no-hardlinks", "--no-checkout", "--", source, src)
    run("git", "-c", "core.autocrlf=false", "checkout", "--quiet", "--detach", REVISION, cwd=src)
    if run("git", "rev-parse", "HEAD", cwd=src, capture=True) != REVISION:
        raise ValueError("Unexpected upstream revision")
    for opts in (["--check"], []):
        run("git", "apply", *opts, HERE / "upstream.patch", cwd=src)
    for relative, destination in overlay():
        shutil.copyfile(HERE / relative, src / destination)
    run("git", "diff", "--check", cwd=src)
    for script in sorted((src / "web").glob("*.js")):
        run("node", "--check", script)
    run("node", "--test", *sorted((src / "tests").glob("*.test.mjs")), HERE / "tests/viewer.test.mjs", cwd=src)
    return src


def visual_studio_generator() -> str:
    # Both builds use -A x64, even when the local CMake defaults to Ninja.
    vswhere = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
    versions = run(vswhere, "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                   "-property", "installationVersion", capture=True)
    installed = {version.split(".")[0] for version in versions.splitlines()}
    generators = json.loads(run("cmake", "-E", "capabilities", capture=True))["generators"]
    matches = [g["name"] for g in generators
               if g["name"].startswith("Visual Studio ") and g["name"].split()[2] in installed]
    if not matches:
        raise RuntimeError("No matching Visual Studio generator. Check the C++ desktop workload and CMake version.")
    return max(matches, key=lambda name: int(name.split()[2]))


def compile_native(src: Path, build: Path, cache: Path | None):
    if os.name != "nt":
        raise OSError("Windows x64 and MSVC are needed to compile the user-session host")
    env = dict(os.environ)
    env["TAILRTC_MBEDTLS_PREFIX"] = str(src / "tailrtc/.deps/mbedtls-min")
    if not env.get("CMAKE_GENERATOR"):
        env["CMAKE_GENERATOR"] = visual_studio_generator()
    arc = src / "tailrtc/.deps/cache" / MBED_FILE
    if cache:
        verify_mbed(cache)
        arc.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(cache, arc)
    # Git Bash puts its GNU tar first on PATH. It interprets the drive letter
    # in the archive's absolute Windows path as a remote host. Prefer Windows
    # tar for the upstream PowerShell build without changing the caller's PATH.
    system32 = Path(os.environ["SystemRoot"]) / "System32"
    mbed_env = dict(env, PATH=str(system32) + os.pathsep + env["PATH"])
    run("powershell.exe", "-NoProfile", "-NonInteractive", "-File",
        src / "tailrtc/scripts/build_mbedtls_min.ps1", "-Architecture", "x64",
        "-CacheDir", arc.parent, "-InstallDir", env["TAILRTC_MBEDTLS_PREFIX"], env=mbed_env)
    verify_mbed(arc)
    run("cmake", "-S", src / "windows", "-B", build, "-A", "x64",
        "-DTAILREMOTE_BUILD_TESTS=OFF", "-DTAILREMOTE_HTTP_TESTS=OFF", env=env)
    tests = ["codux-managed-test", "codux-managed-host-test"]
    run("cmake", "--build", build, "--config", "Release", "--parallel",
        "--target", "CoduxTailRemote", *tests, env=env)
    for test in tests:
        run(build / "Release" / (test + ".exe"))
    return arc


def package(out: Path, src: Path, build: Path, arc: Path):
    package_dir = out / "tailremote"
    package_dir.mkdir()
    shutil.copyfile(build / "Release" / EXE, package_dir / EXE)
    paths = set(run("git", "ls-files", "-z", cwd=src, capture=True).rstrip("\0").split("\0"))
    paths.update(destination for _, destination in overlay())
    for name in sorted(paths):
        if name.startswith("web/"):
            target = package_dir / "Web" / name.removeprefix("web/")
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src / name, target)
    for notice in ("LICENSE", "THIRD_PARTY_LICENSES.md"):
        shutil.copyfile(src / notice, package_dir / notice)
    shutil.copyfile(HERE / "README.md", package_dir / "README.md")

    # Web/source.zip is available to every authorized network user, including
    # when offline. Never include the checkout's .git, build logs or local files.
    source_zip = package_dir / "Web/source.zip"
    with zipfile.ZipFile(source_zip, "w", zipfile.ZIP_DEFLATED) as archive:
        for path in sorted(paths):
            archive.write(src / path, "TailRemote/" + path)
        archive.write(arc, "TailRemote/tailrtc/.deps/cache/" + MBED_FILE)
        for name in ["README.md", "build.py", "upstream.patch"]:
            archive.write(HERE / name, "CoduxAdapter/" + name)
        for relative, _ in overlay():
            archive.write(HERE / relative, "CoduxAdapter/" + relative)

    files = {p.relative_to(package_dir).as_posix(): digest(p)
             for p in sorted(package_dir.rglob("*")) if p.is_file()}
    content = {"upstream": REVISION, "patch": digest(HERE / "upstream.patch"),
               "protocol": 1, "files": files}
    (package_dir / "manifest.json").write_text(
        json.dumps(content, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    verify(package_dir)
    bundle = out / "CoduxTailRemote-windows-x64.zip"
    with zipfile.ZipFile(bundle, "w", zipfile.ZIP_DEFLATED) as archive:
        for file in sorted(package_dir.rglob("*")):
            if file.is_file():
                archive.write(file, file.relative_to(out).as_posix())
    with zipfile.ZipFile(bundle) as archive:
        if archive.testzip() is not None:
            raise ValueError("The package did not pass CRC verification")
    print("Verified", bundle, "SHA256", digest(bundle))


def verify(package_dir: Path):
    metadata = json.loads((package_dir / "manifest.json").read_text(encoding="utf-8"))
    if (metadata["protocol"] != 1 or metadata["upstream"] != REVISION
            or metadata["patch"] != digest(HERE / "upstream.patch")):
        raise ValueError("Unsupported build")
    if any(p.is_symlink() or not p.resolve().is_relative_to(package_dir)
           for p in package_dir.rglob("*")):
        raise ValueError("Link in managed package")
    files = {p.relative_to(package_dir).as_posix(): digest(p)
             for p in package_dir.rglob("*") if p.is_file() and p != package_dir / "manifest.json"}
    if files != metadata["files"]:
        raise ValueError("Package contents differ from manifest")
    for item in (EXE, "Web/index.html", "Web/codux.js", "LICENSE", "THIRD_PARTY_LICENSES.md"):
        if item not in files:
            raise ValueError("Missing " + item)
    with zipfile.ZipFile(package_dir / "Web/source.zip") as src:
        if src.testzip() is not None or hashlib.sha256(src.read("CoduxAdapter/upstream.patch")).hexdigest() != metadata["patch"]:
            raise ValueError("Source verification failed")
        names = set(src.namelist())
        if len(names) != len(src.namelist()) or any(
                Path(name).anchor or "\\" in name or ".." in name.split("/")
                or not name.startswith(("TailRemote/", "CoduxAdapter/")) for name in names):
            raise ValueError("Invalid source archive path")
        for name in ("LICENSE", "THIRD_PARTY_LICENSES.md"):
            if src.read("TailRemote/" + name) != (package_dir / name).read_bytes():
                raise ValueError("License mismatch " + name)
        if hashlib.sha256(src.read("TailRemote/tailrtc/.deps/cache/" + MBED_FILE)).hexdigest() != MBED_HASH:
            raise ValueError("Dependency source mismatch")
        for folder, destination in OVERLAY.items():
            for name in OVERLAY_FILES[folder]:
                source = src.read("TailRemote/" + destination + "/" + name)
                if source != src.read("CoduxAdapter/" + folder + "/" + name):
                    raise ValueError("Adapter source mismatch " + name)
        for path, checksum in files.items():
            if path.startswith("Web/") and path != "Web/source.zip":
                source = src.read("TailRemote/web/" + path.removeprefix("Web/"))
                if hashlib.sha256(source).hexdigest() != checksum:
                    raise ValueError("Viewer source mismatch " + path)
    print("Provider integrity verified", len(files), "files")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, help="Fresh build directory")
    parser.add_argument("--source", default=SOURCE, help="Upstream repository or local Git mirror")
    parser.add_argument("--mbedtls", type=Path, help="Optional pinned upstream archive")
    parser.add_argument("--prepare-only", action="store_true", help="Apply and test the overlay without compiling")
    parser.add_argument("--verify", type=Path, help="Verify an existing unpacked tailremote directory")
    options = parser.parse_args()
    if options.verify:
        verify(options.verify.resolve())
        return
    if not options.out:
        parser.error("supply --out or --verify")
    out = options.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    src = prepare(out, options.source)
    if not options.prepare_only:
        build = out / "build"
        arc = compile_native(src, build, options.mbedtls)
        package(out, src, build, arc)


if __name__ == "__main__":
    main()
