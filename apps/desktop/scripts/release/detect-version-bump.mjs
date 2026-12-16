#!/usr/bin/env node
/* global console, process */

import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const packageManifests = [
  "apps/desktop/Cargo.toml",
  "apps/desktop/runtime/Cargo.toml",
  "apps/agent/Cargo.toml",
  "apps/wrapper-helper/Cargo.toml",
];
const changelogFiles = ["CHANGELOG.md", "CHANGELOG.zh-CN.md"];

export function readManifestVersion(content) {
  return content.match(/^version = "([^"]+)"$/m)?.[1] ?? null;
}

export function compareVersions(left, right) {
  const parts = (value) => {
    const [core, ...prerelease] = value.split("+")[0].split("-");
    return [core.split(".").map(Number), prerelease.join("-").split(".")];
  };
  const [leftCore, leftPre] = parts(left);
  const [rightCore, rightPre] = parts(right);
  for (let index = 0; index < 3; index += 1) {
    if (leftCore[index] !== rightCore[index]) return leftCore[index] - rightCore[index];
  }
  if (!leftPre[0] || !rightPre[0]) return Number(!leftPre[0]) - Number(!rightPre[0]);
  for (let index = 0; index < Math.min(leftPre.length, rightPre.length); index += 1) {
    if (leftPre[index] === rightPre[index]) continue;
    const leftNumeric = /^\d+$/.test(leftPre[index]);
    const rightNumeric = /^\d+$/.test(rightPre[index]);
    if (leftNumeric && rightNumeric) return Number(leftPre[index]) - Number(rightPre[index]);
    if (leftNumeric || rightNumeric) return leftNumeric ? -1 : 1;
    return leftPre[index] < rightPre[index] ? -1 : 1;
  }
  return leftPre.length - rightPre.length;
}

export function detectVersionBump(current, previous) {
  if (!current) throw new Error("Current package version is unavailable.");
  if (!previous) return { bumped: false, reason: "no previous commit carries a package version" };
  if (current === previous) return { bumped: false, reason: "version is unchanged" };
  if (compareVersions(current, previous) <= 0) {
    return { bumped: false, reason: `version went from ${previous} to ${current}` };
  }
  return { bumped: true, reason: `version went from ${previous} to ${current}` };
}

export function hasChangelogSection(content, version) {
  const escaped = version.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(`^## \\[${escaped}\\]`, "m").test(content);
}

function git(args, { allowFailure = false } = {}) {
  const result = spawnSync("git", args, { encoding: "utf8" });
  if (result.status !== 0) {
    if (allowFailure) return null;
    throw new Error(`git ${args.join(" ")} failed: ${(result.stderr || "").trim()}`);
  }
  return result.stdout;
}

function readFileAt(revision, relativePath) {
  return git(["show", `${revision}:${relativePath}`], { allowFailure: true });
}

function main() {
  const scriptArgs = process.argv.slice(2);
  const shaIndex = scriptArgs.indexOf("--sha");
  const revision = shaIndex >= 0 ? scriptArgs[shaIndex + 1] : "HEAD";
  if (!revision) throw new Error("--sha requires a commit.");

  const versions = packageManifests.map((relativePath) => {
    const content = readFileAt(revision, relativePath);
    return content === null ? null : readManifestVersion(content);
  });
  const version = versions[0];
  if (!version) throw new Error(`No package version found at ${revision}.`);
  for (const [index, manifestVersion] of versions.entries()) {
    if (manifestVersion !== version) {
      throw new Error(
        `Package versions are out of sync at ${revision}: ${packageManifests[index]} is ${manifestVersion}, expected ${version}.`,
      );
    }
  }

  const previousContent = readFileAt(`${revision}^1`, packageManifests[0]);
  const previousVersion = previousContent === null ? null : readManifestVersion(previousContent);
  const { bumped, reason } = detectVersionBump(version, previousVersion);
  const changelogReady = changelogFiles.every((relativePath) => {
    const content = readFileAt(revision, relativePath);
    return content !== null && hasChangelogSection(content, version);
  });

  console.log(`version=${version}`);
  console.log(`previous_version=${previousVersion ?? ""}`);
  console.log(`bumped=${bumped}`);
  console.log(`reason=${reason}`);
  console.log(`tag=v${version}`);
  console.log(`changelog_ready=${changelogReady}`);
}

const scriptPath = fileURLToPath(import.meta.url);
if (process.argv[1] && path.resolve(process.argv[1]) === scriptPath) {
  main();
}
