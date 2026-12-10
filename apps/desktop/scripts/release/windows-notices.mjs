import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";

export function sha256(file) {
  return crypto.createHash("sha256").update(fs.readFileSync(file)).digest("hex");
}

export function readWindowsMetadata(root, target, ghostty) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), "codux-metadata-"));
  const output = path.join(temp, "metadata.json");
  const fd = fs.openSync(output, "w");
  try {
    // `--locked` keeps Cargo.lock authoritative; the resolution itself must be
    // allowed to fetch. Workspace metadata covers build and dev dependencies of
    // every member, including crates the release build never downloads, so an
    // offline run fails on a runner whose registry cache only holds what the
    // build needed.
    const args = ["metadata", "--locked", "--format-version", "1", "--filter-platform", target];
    if (ghostty) args.push("--features", "codux/ghostty-vt");
    const result = spawnSync("cargo", args, {
      cwd: root,
      env: { ...process.env },
      stdio: ["ignore", fd, "inherit"],
    });
    if (result.error) throw result.error;
    if (result.status !== 0) throw new Error(`Cargo metadata failed: ${result.status}`);
    return JSON.parse(fs.readFileSync(output, "utf8"));
  } finally {
    fs.closeSync(fd);
    fs.rmSync(temp, { recursive: true, force: true });
  }
}

export function writeWindowsNotices(root, packageDir, metadata, target, ghostty) {
  // Cargo metadata covers workspace resolution, including build and dev dependencies, not a binary link audit.
  const components = metadata.packages.filter((p) => p.source).map((p) => ({
    type: "rust-crate",
    name: p.name,
    version: p.version,
    source: p.source,
    license: p.license ?? null,
    licenseFile: p.license_file ?? null,
  }));
  components.push({
    type: "native", name: "ConPTY", version: null,
    source: "Microsoft Windows Terminal vendored binaries",
    license: "MIT", licenseFile: "conpty-LICENSE",
    files: ["conpty.dll", "OpenConsole.exe"].map((name) => ({ name, sha256: sha256(path.join(packageDir, name)) })),
  });
  if (ghostty) components.push({
    type: "native", name: "Ghostty", version: "1.0.2",
    source: "vt-1.0.2 / 573c4a21e02311ae87844af26b6a7a179f82858e; Zig 0.17.1 offline x86_64-windows-gnu ReleaseFast baseline",
    license: "MIT", licenseFile: "ghostty-LICENSE",
    files: [{ name: "ghostty-vt.dll", sha256: sha256(path.join(packageDir, "ghostty-vt.dll")) }],
  });
  if (ghostty) {
    const nativeDir = path.join(packageDir, "ghostty-third-party");
    const manifest = JSON.parse(fs.readFileSync(path.join(nativeDir, "libghostty-vt-third-party.json"), "utf8"));
    for (const dependency of manifest.third_party.filter((d) => d.use === "linked")) {
      components.push({
        type: "native-dependency", name: dependency.name, version: dependency.version,
        source: dependency.url + (dependency.commit ? "#" + dependency.commit : ""),
        license: dependency.license, licenseFile: "ghostty-third-party/" + dependency.name,
      });
    }
  }
  components.sort((a, b) => {
    const x = JSON.stringify([a.type, a.name, a.version, a.source]);
    const y = JSON.stringify([b.type, b.name, b.version, b.source]);
    return x < y ? -1 : x > y ? 1 : 0;
  });
  const inventory = {
    format: "codux-workspace-dependency-inventory-v1",
    scope: "Windows target-filtered Cargo workspace resolution (including build/dev dependencies) and vendored native binaries; not a linked-binary SBOM or license compliance determination",
    target,
    ghostty,
    cargoLockSha256: sha256(path.join(root, "Cargo.lock")),
    components,
  };
  fs.writeFileSync(path.join(packageDir, "SBOM.json"), JSON.stringify(inventory, null, 2) + "\n");
  const lines = [
    "Codux third-party license inventory",
    inventory.scope,
    "License expressions are upstream manifest declarations. NOT DECLARED requires review.",
    "Native license texts are included alongside this inventory.",
    "",
    ...components.map((c) => `${c.name} ${c.version ?? "(version not recorded)"} | ${c.license ?? "NOT DECLARED"} | ${c.source}${c.licenseFile ? ` | license file: ${c.licenseFile}` : ""}`),
  ];
  fs.writeFileSync(path.join(packageDir, "THIRD-PARTY-NOTICES.txt"), lines.join("\n") + "\n");
}
