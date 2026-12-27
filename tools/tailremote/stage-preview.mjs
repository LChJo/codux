#!/usr/bin/env node
/* global console, process */
// Stage a local Windows development build. No setup.exe, updates or installation.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { stageWindowsRuntime, stageWindowsTailRemote } from "../../apps/desktop/scripts/release/stage-runtime.mjs";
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
if (fs.existsSync(out)) throw new Error("Use a fresh --out directory. Existing files are never replaced.");
for (const file of [exePath, helperPath]) {
  if (!fs.statSync(file).isFile()) throw new Error("Build the desktop and wrapper helper first.");
}
fs.mkdirSync(out);
stageWindowsRuntime({ root, packageDir, appName: "Codux", windowsTarget, exePath, helperPath });
stageWindowsTailRemote({ root, packageDir, provider });
const files = fs.readdirSync(packageDir, { recursive: true })
  .filter((file) => fs.statSync(path.join(packageDir, file)).isFile()).sort();
const hashes = files.map((file) => sha256(path.join(packageDir, file)) + "  Codux/" + file.replaceAll("\\", "/"));
fs.writeFileSync(path.join(out, "SHA256SUMS"), hashes.join("\n") + "\n", { flag: "wx" });
console.log("Staged local trial in", packageDir, "(" + files.length + " files)");
