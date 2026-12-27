import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { readWindowsMetadata, sha256, writeWindowsNotices } from "./windows-notices.mjs";

// Shared by the installer and the local, unsigned machine-workspace test build.
// Staging never prepares release versions, signs artifacts or runs an installer.
export function stageWindowsRuntime({ root, packageDir, appName, windowsTarget, exePath, helperPath, testMetadata }) {
  const desktopRoot = path.join(root, "apps", "desktop");
  const desktopAssetsRoot = path.join(desktopRoot, "runtime-assets");
  fs.mkdirSync(packageDir, { recursive: true });
  fs.copyFileSync(exePath, path.join(packageDir, `${appName}.exe`));
  fs.copyFileSync(path.join(desktopAssetsRoot, "icons", "icon.ico"), path.join(packageDir, "icon.ico"));
  // Vendor the Microsoft-signed ConPTY pair next to the exe: portable-pty
  // sideloads conpty.dll from the app directory, replacing the OS-frozen
  // in-box ConPTY (scrollback-loss/ghosting bugs on older Windows builds).
  const conptyDir = path.join(desktopRoot, "resources", "conpty", "x64");
  fs.copyFileSync(path.join(conptyDir, "conpty.dll"), path.join(packageDir, "conpty.dll"));
  fs.copyFileSync(path.join(conptyDir, "OpenConsole.exe"), path.join(packageDir, "OpenConsole.exe"));
  fs.copyFileSync(path.join(conptyDir, "LICENSE"), path.join(packageDir, "conpty-LICENSE"));
  // Every supported Windows x64 installer ships the experimental backend;
  // the user's runtime preference still defaults to Alacritty.
  const ghostty = windowsTarget === "x86_64-pc-windows-msvc";
  if (ghostty) {
    const ghosttyDir = path.join(desktopRoot, "resources", "ghostty", "x64");
    const pinned = path.join(ghosttyDir, "ghostty-vt.dll");
    const deployed = path.join(path.dirname(exePath), "ghostty-vt.dll");
    const expectedHash = "ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6";
    if (!fs.existsSync(deployed) || !fs.existsSync(pinned) ||
        sha256(deployed) !== expectedHash || sha256(pinned) !== expectedHash) {
      throw new Error("Ghostty DLL missing or pin mismatch; build desktop with --features ghostty-vt");
    }
    fs.copyFileSync(pinned, path.join(packageDir, "ghostty-vt.dll"));
    fs.copyFileSync(path.join(ghosttyDir, "LICENSE"), path.join(packageDir, "ghostty-LICENSE"));
    fs.cpSync(path.join(ghosttyDir, "third-party"), path.join(packageDir, "ghostty-third-party"), { recursive: true });
  }
  writeWindowsNotices(root, packageDir, testMetadata ?? readWindowsMetadata(root, windowsTarget, ghostty), windowsTarget, ghostty);
  stageRuntimeAssets(desktopAssetsRoot, path.join(packageDir, "runtime-root"));
  fs.copyFileSync(
    helperPath,
    path.join(packageDir, "runtime-root", "scripts", "wrappers", "codux-wrapper-helper.exe"),
  );
}

// The preview and installer ship exactly the same verified, user-session
// provider. Neither the native test executables nor the build tree are staged.
export function stageWindowsTailRemote({ root, packageDir, provider }) {
  const installed = path.join(packageDir, "tailremote");
  const verify = (folder) => {
    execFileSync(process.platform === "win32" ? "python" : "python3",
      [path.join(root, "tools", "tailremote", "build.py"), "--verify", folder],
      { cwd: root, stdio: "inherit", windowsHide: true });
  };
  verify(provider);
  fs.cpSync(provider, installed, { recursive: true, errorOnExist: true, force: false });
  verify(installed);

  const manifest = JSON.parse(fs.readFileSync(path.join(installed, "manifest.json"), "utf8"));
  const sbom = path.join(packageDir, "SBOM.json");
  const inventory = JSON.parse(fs.readFileSync(sbom, "utf8"));
  const source = "https://github.com/LewisOrton/tailremote/tree/" + manifest.upstream;
  inventory.components.push({
    type: "native", name: "CoduxTailRemote", version: manifest.upstream,
    source, patchSha256: manifest.patch, license: "AGPL-3.0-only",
    licenseFile: "tailremote/LICENSE", thirdPartyNotices: "tailremote/THIRD_PARTY_LICENSES.md",
    correspondingSource: "tailremote/Web/source.zip",
    files: Object.entries(manifest.files).map(([name, digest]) => ({ name: "tailremote/" + name, sha256: digest })),
  });
  fs.writeFileSync(sbom, JSON.stringify(inventory, null, 2) + "\n");
  fs.appendFileSync(path.join(packageDir, "THIRD-PARTY-NOTICES.txt"),
    "\nCoduxTailRemote | AGPLv3 | " + source + "\n" +
    "License: tailremote/LICENSE\nDependencies: tailremote/THIRD_PARTY_LICENSES.md\n" +
    "Corresponding source and build instructions: tailremote/Web/source.zip\n");
}

export function stageRuntimeAssets(desktopAssetsRoot, destination) {
  fs.rmSync(destination, { recursive: true, force: true });
  fs.cpSync(desktopAssetsRoot, destination, {
    recursive: true,
    dereference: true,
    preserveTimestamps: true,
  });
  materializeSymlinks(destination);
  assertRuntimeBootstrapAssets(destination);
}

function materializeSymlinks(rootPath) {
  for (const entry of fs.readdirSync(rootPath, { withFileTypes: true })) {
    const entryPath = path.join(rootPath, entry.name);
    if (entry.isSymbolicLink()) {
      materializeSymlink(entryPath);
      continue;
    }
    if (entry.isDirectory()) {
      materializeSymlinks(entryPath);
    }
  }
}

function materializeSymlink(linkPath) {
  const targetPath = fs.realpathSync(linkPath);
  const targetStat = fs.statSync(targetPath);
  fs.rmSync(linkPath, { recursive: true, force: true });
  if (targetStat.isDirectory()) {
    fs.cpSync(targetPath, linkPath, {
      recursive: true,
      dereference: true,
      preserveTimestamps: true,
    });
    materializeSymlinks(linkPath);
    return;
  }
  fs.copyFileSync(targetPath, linkPath);
  fs.chmodSync(linkPath, targetStat.mode);
}

function assertRuntimeBootstrapAssets(runtimeRoot) {
  const required = [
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
  ];
  const missing = required.filter((relativePath) => !fs.existsSync(path.join(runtimeRoot, relativePath)));
  if (missing.length > 0) {
    throw new Error(`runtime-root packaging is incomplete: ${missing.join(", ")}`);
  }
}
