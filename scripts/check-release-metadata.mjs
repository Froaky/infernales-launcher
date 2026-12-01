#!/usr/bin/env node
// Checks that everything a release is named after says the same thing: the Git tag, the version
// in `app/src-tauri/tauri.conf.json`, the version of the Cargo workspace and the product name.
// SignPath (docs/FIRMA-DE-CODIGO.md, section 2) needs the product name and version to be the
// same in every build, so a mismatch has to stop the release before anything is built.
//
// Usage: node scripts/check-release-metadata.mjs [vX.Y.Z]
// Without a tag (also when RELEASE_TAG is unset) it only compares the files with each other.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

/** The one product name every build must carry. */
export const PRODUCT_NAME = "Infernales";

const CARGO_MANIFEST = "Cargo.toml";
const TAURI_CONFIG = "app/src-tauri/tauri.conf.json";
const TAG_PATTERN = /^v(\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)$/;

/**
 * Reads `[workspace.package] version` from the text of a Cargo manifest.
 * A line scan is enough here and avoids a TOML dependency in the repository scripts.
 * @param {string} manifest contents of the workspace `Cargo.toml`
 * @returns {string | null} the version, or null when the manifest does not declare one
 */
export function readWorkspaceVersion(manifest) {
  let inWorkspacePackage = false;
  for (const line of manifest.split(/\r?\n/)) {
    const section = line.match(/^\s*\[([^\]]+)\]\s*(?:#.*)?$/);
    if (section) inWorkspacePackage = section[1].trim() === "workspace.package";
    const version = inWorkspacePackage && line.match(/^\s*version\s*=\s*"([^"]*)"/);
    if (version) return version[1];
  }
  return null;
}

/**
 * Lists everything that does not match, as human-readable lines. Empty means consistent.
 * @param {{tag?: string | null, tauriConfig: {productName?: string, version?: string}, workspaceVersion: string | null}} input
 * @returns {string[]}
 */
export function findProblems({ tag, tauriConfig, workspaceVersion }) {
  const problems = [];
  const tauriVersion = tauriConfig.version ?? null;

  if (tauriConfig.productName !== PRODUCT_NAME) {
    problems.push(
      `productName in ${TAURI_CONFIG} is "${tauriConfig.productName}", it must be "${PRODUCT_NAME}".`,
    );
  }
  if (tauriVersion === null) problems.push(`${TAURI_CONFIG} has no "version".`);
  if (workspaceVersion === null) problems.push(`${CARGO_MANIFEST} has no [workspace.package] version.`);
  if (tauriVersion !== null && workspaceVersion !== null && tauriVersion !== workspaceVersion) {
    problems.push(
      `${TAURI_CONFIG} says ${tauriVersion} but the Cargo workspace says ${workspaceVersion}.`,
    );
  }
  if (tag) problems.push(...findTagProblems(tag, tauriVersion, workspaceVersion));
  return problems;
}

function findTagProblems(tag, tauriVersion, workspaceVersion) {
  const match = tag.match(TAG_PATTERN);
  if (!match) return [`The tag "${tag}" is not of the form vX.Y.Z (or vX.Y.Z-suffix).`];
  const problems = [];
  for (const [source, version] of [
    [TAURI_CONFIG, tauriVersion],
    [`the Cargo workspace (${CARGO_MANIFEST})`, workspaceVersion],
  ]) {
    if (version !== null && version !== match[1]) {
      problems.push(`The tag "${tag}" does not match the version ${version} of ${source}.`);
    }
  }
  return problems;
}

function main() {
  const tag = process.argv[2] ?? process.env.RELEASE_TAG ?? "";
  const problems = findProblems({
    tag,
    tauriConfig: JSON.parse(readFileSync(TAURI_CONFIG, "utf8")),
    workspaceVersion: readWorkspaceVersion(readFileSync(CARGO_MANIFEST, "utf8")),
  });
  if (problems.length > 0) {
    console.error(problems.map((problem) => `FAIL ${problem}`).join("\n"));
    process.exit(1);
  }
  console.log(`Release metadata is consistent (${PRODUCT_NAME}${tag ? `, ${tag}` : ", no tag given"}).`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
