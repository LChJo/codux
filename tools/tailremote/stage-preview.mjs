#!/usr/bin/env node
/* global console, process */
// Stage a local Windows development build. No setup.exe, updates or installation.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { parseArgs } from "node:util";
import { stageWindowsRuntime } from "../../apps/desktop/scripts/release/stage-runtime.mjs";
import { sha256 } from "../../apps/desktop/scripts/release/windows-notices.mjs";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../..");
const { values } = parseArgs({
  options: {
    provider: { type: "string" },
    out: { type: "string" },
    "target-dir": { type: "string", default: "target/codux-machine-preview" },
  },
});
if (!values.provider || !values.out) {
  throw new Error("Expected --provider <built tailremote directory> --out <fresh directory> [--target-dir <cargo build root>]");
}
const windowsTarget = "x86_64-pc-windows-msvc";
const binaryDir = path.resolve(values["target-dir"], windowsTarget, "release");
const exePath = path.join(binaryDir, "codux.exe");
const helperPath = path.join(binaryDir, "codux-wrapper-helper.exe");
const provider = fs.realpathSync(values.provider);
const out = path.resolve(values.out);
const packageDir = path.join(out, "Codux");
const installed = path.join(packageDir, "tailremote");

function verifyProvider(folder) {
  execFileSync("python", [path.join(here, "build.py"), "--verify", folder], {
    cwd: root, stdio: "inherit", windowsHide: true,
  });
}

if (fs.existsSync(out)) throw new Error("Use a fresh --out directory. Existing files are never replaced.");
for (const file of [exePath, helperPath]) {
  if (!fs.statSync(file).isFile()) throw new Error("Build the desktop and wrapper helper first.");
}
verifyProvider(provider);
fs.mkdirSync(out);
stageWindowsRuntime({ root, packageDir, appName: "Codux", windowsTarget, exePath, helperPath });
fs.cpSync(provider, installed, { recursive: true, errorOnExist: true, force: false });
verifyProvider(installed);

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
const files = fs.readdirSync(packageDir, { recursive: true })
  .filter((file) => fs.statSync(path.join(packageDir, file)).isFile()).sort();
const hashes = files.map((file) => sha256(path.join(packageDir, file)) + "  Codux/" + file.replaceAll("\\", "/"));
fs.writeFileSync(path.join(out, "SHA256SUMS"), hashes.join("\n") + "\n", { flag: "wx" });
console.log("Staged local trial in", packageDir, "(" + files.length + " files)");
