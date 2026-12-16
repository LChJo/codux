#!/usr/bin/env node

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

import {
  compareVersions,
  detectVersionBump,
  hasChangelogSection,
  readManifestVersion,
} from "./detect-version-bump.mjs";

assert.equal(readManifestVersion('[package]\nname = "codux"\nversion = "2.1.16"\n'), "2.1.16");
assert.equal(readManifestVersion('[package]\nname = "codux"\n'), null);

assert.ok(compareVersions("2.1.16", "2.1.15") > 0);
assert.ok(compareVersions("2.1.15", "2.1.16") < 0);
assert.equal(compareVersions("2.1.16", "2.1.16"), 0);
assert.ok(compareVersions("2.2.0", "2.1.99") > 0);
assert.ok(compareVersions("3.0.0", "2.99.99") > 0);
assert.ok(compareVersions("2.1.16", "2.1.16-beta.1") > 0);
assert.ok(compareVersions("2.1.16-beta.2", "2.1.16-beta.1") > 0);
assert.ok(compareVersions("2.1.16-beta.10", "2.1.16-beta.9") > 0);
assert.ok(compareVersions("2.1.16-beta.1", "2.1.16-alpha.9") > 0);

assert.deepEqual(detectVersionBump("2.1.16", "2.1.15"), {
  bumped: true,
  reason: "version went from 2.1.15 to 2.1.16",
});
assert.equal(detectVersionBump("2.1.16", "2.1.16").bumped, false);
assert.equal(detectVersionBump("2.1.15", "2.1.16").bumped, false);
assert.equal(detectVersionBump("2.1.16", null).bumped, false);
assert.throws(() => detectVersionBump(null, "2.1.15"), /Current package version/);

assert.equal(hasChangelogSection("## [Unreleased]\n\n## [2.1.16] - 2026-12-15\n", "2.1.16"), true);
assert.equal(hasChangelogSection("## [Unreleased]\n\n## [2.1.16] - 2026-12-15\n", "2.1.1"), false);
assert.equal(hasChangelogSection("## [2.1.1] - 2026-01-01\n", "2.1.16"), false);

const scriptPath = fileURLToPath(new URL("./detect-version-bump.mjs", import.meta.url));
const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), "codux-version-bump-detect-"));
const git = (args) => {
  const result = spawnSync("git", args, { cwd: tempRoot, encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr || result.stdout);
  return result.stdout;
};
const writeManifests = (version) => {
  for (const [relativePath, packageName] of [
    ["apps/desktop/Cargo.toml", "codux"],
    ["apps/desktop/runtime/Cargo.toml", "codux-runtime"],
    ["apps/agent/Cargo.toml", "codux-agent"],
    ["apps/wrapper-helper/Cargo.toml", "codux-wrapper-helper"],
  ]) {
    const filePath = path.join(tempRoot, relativePath);
    fs.mkdirSync(path.dirname(filePath), { recursive: true });
    fs.writeFileSync(
      filePath,
      `[package]\nname = "${packageName}"\nversion = "${version}"\nedition = "2024"\n`,
      "utf8",
    );
  }
};
const writeChangelogs = (section) => {
  for (const relativePath of ["CHANGELOG.md", "CHANGELOG.zh-CN.md"]) {
    fs.writeFileSync(path.join(tempRoot, relativePath), `# Changelog\n\n## [Unreleased]\n${section}`, "utf8");
  }
};
const runDetect = (args = []) => {
  const result = spawnSync(process.execPath, [scriptPath, ...args], { cwd: tempRoot, encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr || result.stdout);
  return Object.fromEntries(
    result.stdout
      .trim()
      .split("\n")
      .map((line) => {
        const separator = line.indexOf("=");
        return [line.slice(0, separator), line.slice(separator + 1)];
      }),
  );
};

try {
  git(["init", "--quiet", "--initial-branch=main"]);
  git(["config", "user.name", "Codux Test"]);
  git(["config", "user.email", "codux-test@example.invalid"]);

  writeManifests("2.1.15");
  writeChangelogs("");
  git(["add", "."]);
  git(["commit", "--quiet", "-m", "base"]);

  writeManifests("2.1.16");
  writeChangelogs("\n## [2.1.16] - 2026-12-15\n\n### Fixed\n\n- Something.\n");
  git(["add", "."]);
  git(["commit", "--quiet", "-m", "bump"]);

  const bumped = runDetect();
  assert.equal(bumped.version, "2.1.16");
  assert.equal(bumped.previous_version, "2.1.15");
  assert.equal(bumped.bumped, "true");
  assert.equal(bumped.tag, "v2.1.16");
  assert.equal(bumped.changelog_ready, "true");

  fs.writeFileSync(path.join(tempRoot, "CHANGELOG.zh-CN.md"), "# 更新日志\n\n## [Unreleased]\n", "utf8");
  git(["add", "."]);
  git(["commit", "--quiet", "-m", "drop changelog section"]);
  const missingNotes = runDetect(["--sha", "HEAD"]);
  assert.equal(missingNotes.version, "2.1.16");
  assert.equal(missingNotes.bumped, "false");
  assert.equal(missingNotes.changelog_ready, "false");

  writeManifests("2.1.15");
  writeChangelogs("\n## [2.1.15] - 2026-12-14\n");
  git(["add", "."]);
  git(["commit", "--quiet", "-m", "downgrade"]);
  const downgraded = runDetect();
  assert.equal(downgraded.bumped, "false");
  assert.match(downgraded.reason, /2\.1\.16 to 2\.1\.15/);

  const baseCommit = git(["rev-parse", "HEAD~3"]).trim();
  const root = runDetect(["--sha", baseCommit]);
  assert.equal(root.bumped, "false");
  assert.equal(root.previous_version, "");

  fs.writeFileSync(
    path.join(tempRoot, "apps/agent/Cargo.toml"),
    '[package]\nname = "codux-agent"\nversion = "9.9.9"\nedition = "2024"\n',
    "utf8",
  );
  git(["add", "."]);
  git(["commit", "--quiet", "-m", "out of sync"]);
  const outOfSync = spawnSync(process.execPath, [scriptPath], { cwd: tempRoot, encoding: "utf8" });
  assert.notEqual(outOfSync.status, 0);
  assert.match(outOfSync.stderr, /out of sync/);
} finally {
  fs.rmSync(tempRoot, { recursive: true, force: true });
}

console.log("version bump detection test passed");
