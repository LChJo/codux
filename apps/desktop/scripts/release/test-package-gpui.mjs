#!/usr/bin/env node
/* global console, process */

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";

if (process.platform === "win32") {
  const guardDir = fs.mkdtempSync(path.join(os.tmpdir(), "codux-package-guard-"));
  const errorPath = path.join(guardDir, "stderr");
  const errorFd = fs.openSync(errorPath, "w");
  try {
    const localGuardResult = spawnSync(process.execPath, ["apps/desktop/scripts/release/package-gpui.mjs"], {
      cwd: process.cwd(),
      env: {
        ...process.env,
        CODUX_PACKAGE_GPUI_TEST_MODE: "false",
        CODUX_PACKAGE_VERSION_PREPARED: "",
        GITHUB_ACTIONS: "",
        RELEASE_STAGE_DIR: path.join(guardDir, "stage"),
      },
      stdio: ["ignore", "ignore", errorFd],
    });
    assert.ifError(localGuardResult.error);
    assert.notEqual(localGuardResult.status, 0);
    assert.match(
      fs.readFileSync(errorPath, "utf8"),
      /Local packaging must increment and build the version first\. Run tools\/package-windows\.ps1/,
    );
  } finally {
    fs.closeSync(errorFd);
    fs.rmSync(guardDir, { recursive: true, force: true });
  }
}

process.env.CODUX_PACKAGE_GPUI_TEST_MODE = "true";
process.env.RELEASE_STAGE_DIR = "target/release-package-test";

const { __testPackageWindows, __testStageRuntimeAssets, __testWindowsNsisScript } = await import("./package-gpui.mjs");

const script = __testWindowsNsisScript(
  path.join("C:", "tmp", "Codux"),
  path.join("C:", "tmp", "codux-setup.exe"),
);

assert.match(script, /!include MUI2\.nsh/);
assert.match(script, /ManifestDPIAware true/);
const packageVersion = fs.readFileSync("apps/desktop/Cargo.toml", "utf8")
  .match(/^version = "([^"]+)"$/m)[1];
const [versionCore, prerelease = ""] = packageVersion.split("-");
const revision = prerelease.match(/(?:^|\.)(\d+)$/)?.[1] || "0";
assert.ok(script.includes(`VIProductVersion "${versionCore}.${revision}"`));
assert.ok(script.includes(`VIAddVersionKey /LANG=0 "ProductVersion" "${packageVersion}"`));
assert.match(script, /!insertmacro MUI_PAGE_DIRECTORY/);
assert.match(script, /!insertmacro MUI_LANGUAGE "English"/);
assert.match(script, /!insertmacro MUI_LANGUAGE "SimpChinese"/);
assert.match(script, /MUI_HEADERIMAGE_BITMAP/);
assert.doesNotMatch(script, /MUI_PAGE_WELCOME/);
assert.doesNotMatch(script, /Page custom/);
assert.match(script, /Function EnsureCoduxCanBeUpdated/);
assert.match(script, /Codux is still running or the executable is locked/);
assert.match(script, /CreateShortcut "\$DESKTOP\\Codux\.lnk"/);
assert.match(script, /CreateShortcut "\$SMPROGRAMS\\Codux\\Codux\.lnk"/);
assert.match(script, /Uninstall\\Codux"$/m);
assert.match(script, /"UninstallString"/);
assert.match(script, /Exec '"\$INSTDIR\\Codux\.exe"'/);
for (const file of ["ghostty-vt.dll", "ghostty-LICENSE", "THIRD-PARTY-NOTICES.txt", "SBOM.json"]) {
  assert.ok(script.includes('Delete "$INSTDIR\\' + file + '"'), `uninstall should remove ${file}`);
}
assert.match(script, /RMDir \/r "\$INSTDIR\\Data"/);
assert.ok(script.split('Section "Uninstall"')[0].includes('Delete "$INSTDIR\\ghostty-vt.dll"'));
assert.ok(script.includes('RMDir /r "$INSTDIR\\ghostty-third-party"'));
assert.match(script, /\/SD IDNO/);

for (const section of script.split('Section "Uninstall"')) {
  assert.ok(section.includes('IfFileExists "$INSTDIR\\tailremote\\CoduxTailRemote.exe"'));
  assert.ok(section.includes('IfFileExists "$INSTDIR\\tailremote\\manifest.json"'));
  assert.ok(section.includes('RMDir /r "$INSTDIR\\tailremote"'));
}
assert.ok(script.includes('FileOpen $0 "$INSTDIR\\tailremote\\CoduxTailRemote.exe" a'));
assert.ok(script.indexOf('RMDir /r "$INSTDIR\\tailremote"') < script.indexOf('File /r "'));

const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), "codux-package-runtime-"));
try {
  const runtimeRoot = path.join(tempDir, "runtime-root");
  __testStageRuntimeAssets(runtimeRoot);
  for (const relativePath of [
    "scripts/shell-hooks/dmux-ai-hook.zsh",
    "scripts/shell-hooks/zsh/.zlogin",
    "scripts/shell-hooks/zsh/.zprofile",
    "scripts/shell-hooks/zsh/.zshenv",
    "scripts/shell-hooks/zsh/.zshrc",
    "scripts/wrappers/tool-wrapper.sh",
    "scripts/wrappers/dmux-ai-state.sh",
    "scripts/wrappers/codux-ssh.ps1",
    "scripts/wrappers/codux-db.ps1",
    "scripts/wrappers/bin/codex",
    "scripts/wrappers/bin/codux-ssh",
    "scripts/wrappers/bin/codux-ssh.ps1",
    "scripts/wrappers/bin/codux-db",
    "scripts/wrappers/bin/codux-db.ps1",
  ]) {
    assert.equal(fs.existsSync(path.join(runtimeRoot, relativePath)), true, `${relativePath} should be packaged`);
  }
  assertNoSymlinks(runtimeRoot);
} finally {
  fs.rmSync(tempDir, { recursive: true, force: true });
}

console.log("package-gpui installer test passed");

if (process.platform === "win32") {
  const binaryDir = fs.mkdtempSync(path.join(os.tmpdir(), "codux-package-binaries-"));
  const packageDir = fs.mkdtempSync(path.join(os.tmpdir(), "codux-package-output-"));
  try {
    fs.writeFileSync(path.join(binaryDir, "codux.exe"), "gui");
    fs.writeFileSync(path.join(binaryDir, "codux-wrapper-helper.exe"), "console-helper");
    const oldBinaryDir = process.env.CODUX_RELEASE_BINARY_DIR;
    const oldTestPackageDir = process.env.CODUX_TEST_PACKAGE_DIR;
    const oldSkipMakensis = process.env.CODUX_TEST_SKIP_MAKENSIS;
    process.env.CODUX_RELEASE_BINARY_DIR = binaryDir;
    process.env.CODUX_TEST_PACKAGE_DIR = packageDir;
    process.env.CODUX_TEST_SKIP_MAKENSIS = "true";
    const metadata = {
      packages: [
        { name: "sample", version: "1.2.3", source: "registry+fixture", license: "MIT OR Apache-2.0", license_file: null },
        { name: "unlisted", version: "1.0.0", source: "git+fixture", license: null, license_file: null },
      ],
    };
    const ghosttyDir = path.join("apps", "desktop", "resources", "ghostty", "x64");
    assert.throws(() => __testPackageWindows(metadata), /Ghostty/);
    fs.copyFileSync(path.join(ghosttyDir, "ghostty-vt.dll"), path.join(binaryDir, "ghostty-vt.dll"));
    __testPackageWindows(metadata);
    const sbom = JSON.parse(fs.readFileSync(path.join(packageDir, "SBOM.json"), "utf8"));
    assert.ok(sbom.components.some((c) => c.name === "sample" && c.license === "MIT OR Apache-2.0"));
    assert.ok(sbom.components.some((c) => c.name === "unlisted" && c.license === null));
    assert.ok(sbom.components.some((c) => c.name === "ConPTY"));
    assert.equal(sbom.ghostty, true);
    const notices = fs.readFileSync(path.join(packageDir, "THIRD-PARTY-NOTICES.txt"), "utf8");
    assert.match(notices, /sample.*MIT OR Apache-2.0/);
    assert.match(notices, /unlisted.*NOT DECLARED/);
    const firstSbom = fs.readFileSync(path.join(packageDir, "SBOM.json"), "utf8");
    __testPackageWindows({ packages: [...metadata.packages].reverse() });
    assert.equal(fs.readFileSync(path.join(packageDir, "SBOM.json"), "utf8"), firstSbom);
    assert.equal(fs.readFileSync(path.join(packageDir, "THIRD-PARTY-NOTICES.txt"), "utf8"), notices);
    for (const [source, dest] of [["ghostty-vt.dll", "ghostty-vt.dll"], ["LICENSE", "ghostty-LICENSE"]]) {
      assert.deepEqual(fs.readFileSync(path.join(packageDir, dest)), fs.readFileSync(path.join(ghosttyDir, source)));
    }
    const onScript = __testWindowsNsisScript(packageDir, path.join(packageDir, "setup.exe"));
    assert.ok(!onScript.split('Section "Uninstall"')[0].includes('Delete "$INSTDIR\\ghostty-vt.dll"'));
    const onSbom = JSON.parse(fs.readFileSync(path.join(packageDir, "SBOM.json"), "utf8"));
    assert.ok(onSbom.components.some((c) => c.name === "Ghostty" && c.version === "1.0.2" && c.license === "MIT"));
    assert.equal(fs.existsSync(path.join(packageDir, "ghostty-vt.lib")), false);
    assert.ok(onSbom.components.some((c) => c.name === "uucode" && c.license === "MIT AND Unicode-3.0"));
    assert.ok(fs.existsSync(path.join(packageDir, "ghostty-third-party", "uucode", "LICENSE.md")));
    fs.writeFileSync(path.join(binaryDir, "ghostty-vt.dll"), "not the pin");
    assert.throws(() => __testPackageWindows(metadata), /pin mismatch/);
    process.env.CODUX_RELEASE_BINARY_DIR = oldBinaryDir;
    process.env.CODUX_TEST_PACKAGE_DIR = oldTestPackageDir;
    process.env.CODUX_TEST_SKIP_MAKENSIS = oldSkipMakensis;

    assert.equal(
      fs.readFileSync(path.join(packageDir, "runtime-root", "scripts", "wrappers", "codux-wrapper-helper.exe"), "utf8"),
      "console-helper",
      "Windows package should include the console wrapper helper",
    );
    for (const conptyFile of ["conpty.dll", "OpenConsole.exe", "conpty-LICENSE"]) {
      assert.equal(
        fs.existsSync(path.join(packageDir, conptyFile)),
        true,
        `Windows package should vendor the ConPTY pair (${conptyFile})`,
      );
    }

    const outputDir = path.join(
      process.cwd(),
      process.env.RELEASE_STAGE_DIR,
      process.env.RELEASE_BUILD_ID || `${process.platform}-${process.arch}`,
    );
    assert.equal(
      fs.readdirSync(outputDir).some((name) => name.endsWith("-setup.exe")),
      true,
      "mock installer should be produced",
    );
  } finally {
    fs.rmSync(binaryDir, { recursive: true, force: true });
    fs.rmSync(packageDir, { recursive: true, force: true });
  }
}

function assertNoSymlinks(root) {
  for (const entry of fs.readdirSync(root, { withFileTypes: true })) {
    const entryPath = path.join(root, entry.name);
    assert.equal(entry.isSymbolicLink(), false, `${entryPath} should not be a symlink`);
    if (entry.isDirectory()) {
      assertNoSymlinks(entryPath);
    }
  }
}
