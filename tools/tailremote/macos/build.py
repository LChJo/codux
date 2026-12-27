#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Build the private TailRemote host and its offline viewer inside Codux.app."""
import argparse
import hashlib
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
VERSION = "2.5.1"
NAME = "CoduxTailRemote"
UPSTREAM = (
    f"tailremote-{VERSION}.tar.gz",
    f"https://codeload.github.com/LewisOrton/tailremote/tar.gz/refs/tags/v{VERSION}",
    "7a08607488d5c9c4dcac6c615f8e23a891b88fad2ec89601b18bc82e8b39472c",
)
MBEDTLS = (
    "mbedtls-3.6.4.tar.bz2",
    "https://github.com/Mbed-TLS/mbedtls/releases/download/mbedtls-3.6.4/mbedtls-3.6.4.tar.bz2",
    "ec35b18a6c593cf98c3e30db8b98ff93e8940a8c4e690e66b41dfc011d678110",
)


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def archive(cache, pin):
    name, url, digest = pin
    path = cache / name
    if not path.exists():
        cache.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            downloaded = Path(tmp) / name
            run("/usr/bin/curl", "-fsSL", "--proto", "=https", "--retry", "3",
                "--output", downloaded, url)
            if hashlib.sha256(downloaded.read_bytes()).hexdigest() != digest:
                raise SystemExit(f"Unexpected SHA-256 for {url}")
            downloaded.replace(path)
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise SystemExit(f"Unexpected SHA-256 for cached {path}")
    return path


def prepare(root, source, mbed):
    run("/usr/bin/tar", "-xzf", source, "--strip-components", "1", "-C", root)
    run("/usr/bin/patch", "-s", "-p1", "-F0", "-i", HERE / "managed.patch", cwd=root)
    # SwiftPM discovers every Swift file in the target. Keep the menu bar,
    # installer, privileged service, login item and update entry points out.
    target = root / "macos/Sources/TailRemote"
    unused = root / "unused"
    unused.mkdir()
    for name in ("UI", "App.swift", "CLI.swift", "Updater.swift", "UpdaterInstall.swift",
                 "UpdaterTypes.swift", "NonModalAlert.swift", "AITroubleshoot.swift",
                 "Platform/LoginItemService.swift", "Platform/PrivilegedInputDaemon.swift"):
        (target / name).rename(unused / Path(name).name)
    shutil.copy2(HERE / "CoduxHost.swift", target)
    deps = root / "tailrtc/.deps/cache"
    deps.mkdir(parents=True)
    shutil.copy2(mbed, deps)


def compile_host(root, arch):
    run("/bin/bash", "tailrtc/scripts/build_mbedtls_min.sh", cwd=root,
        env=dict(os.environ, ARCH=arch))
    env = dict(os.environ, TAILRTC_DTLS_SERVER_ONLY="1",
               TAILRTC_MBEDTLS_PREFIX=str(root / "tailrtc/.deps/mbedtls-min"))
    run("swift", "build", "-c", "release", "--arch", arch, "--product", "TailRemote",
        "-Xswiftc", "-DTAILREMOTE_RELEASE_APP", "-Xswiftc", "-Osize",
        "-Xlinker", "-dead_strip", cwd=root / "macos", env=env)
    return root / f"macos/.build/{arch}-apple-macosx/release/TailRemote"


def build(contents, arch, cache):
    source, mbed = archive(cache, UPSTREAM), archive(cache, MBEDTLS)
    with tempfile.TemporaryDirectory(prefix="codux-tailremote-") as tmp:
        root = Path(tmp)
        prepare(root, source, mbed)
        archs = ["arm64", "x86_64"] if arch == "universal" else [arch]
        binaries = [compile_host(root, item) for item in archs]
        app = contents / "Helpers" / f"{NAME}.app" / "Contents"
        exe = app / "MacOS" / NAME
        exe.parent.mkdir(parents=True)
        if len(binaries) == 1:
            shutil.copy2(binaries[0], exe)
        else:
            run("xcrun", "lipo", "-create", *binaries, "-output", exe)
        run("xcrun", "lipo", exe, "-verify_arch", *archs)
        packaging = root / "macos/Packaging"
        info = plistlib.loads((packaging / "Info.plist").read_bytes())
        info.update(
            CFBundleIdentifier="com.duxweb.codux.tailremote",
            CFBundleExecutable=NAME,
            CFBundleName="Codux TailRemote",
            CFBundleDisplayName="Codux TailRemote",
            CFBundleShortVersionString=VERSION,
            CFBundleVersion=VERSION,
            NSLocalNetworkUsageDescription="Share this Mac with an authorized Codux device on your local network.",
        )
        (app / "Info.plist").write_bytes(plistlib.dumps(info))
        resources = app / "Resources"
        web = resources / "Web"
        shutil.copytree(root / "web", web)
        shutil.copy2(packaging / info["CFBundleIconFile"], resources)
        for name in ("LICENSE", "THIRD_PARTY_LICENSES.md"):
            shutil.copy2(root / name, resources)
        # Include the original source archives, local changes and their build
        # instructions. A recipient can rebuild with --cache . while offline.
        with zipfile.ZipFile(web / "source.zip", "w", zipfile.ZIP_DEFLATED) as out:
            for item in (source, mbed, root / "LICENSE", root / "THIRD_PARTY_LICENSES.md",
                         HERE / "build.py", HERE / "managed.patch", HERE / "CoduxHost.swift",
                         HERE / "README.md"):
                out.write(item, item.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--contents", type=Path, required=True)
    parser.add_argument("--arch", choices=("arm64", "x86_64", "universal"), required=True)
    parser.add_argument("--cache", type=Path, default=Path("target/tailremote-macos/cache"))
    options = parser.parse_args()
    build(options.contents.resolve(), options.arch, options.cache.resolve())
