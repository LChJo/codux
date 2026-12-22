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
