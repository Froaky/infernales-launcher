#!/usr/bin/env node
// Enforces the dependency rule of AGENTS.md section 2: code only depends inwards.
// Reads `cargo metadata` and fails when a workspace crate depends on something it must not.
// Only normal and build dependencies are checked; dev-dependencies are ignored on purpose
// (tests may use fakes and test runners that production code must not know about).
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

/** Crates every inner layer may use besides its explicit allowances. */
const CORE_LIBRARIES = ["thiserror", "serde"];

/**
 * Layer rules by workspace crate name. `allowOnly` is a closed list; `forbid` is a list of
 * names (or prefixes ending in `*`) that are refused while everything else is allowed.
 * Crates that are not listed here are composition roots (the CLI, the Tauri app): no limits.
 */
export const LAYER_RULES = {
  "launcher-domain": { allowOnly: [...CORE_LIBRARIES] },
  "launcher-app": { allowOnly: ["launcher-domain", ...CORE_LIBRARIES] },
  "launcher-infra": { forbid: ["tauri", "tauri-*", "launcher-cli"] },
};

function matchesPattern(name, pattern) {
  return pattern.endsWith("*") ? name.startsWith(pattern.slice(0, -1)) : name === pattern;
}

/** Names of the dependencies that count for layering (normal and build, not dev). */
function checkedDependencies(pkg) {
  return pkg.dependencies.filter((dep) => dep.kind !== "dev").map((dep) => dep.name);
}

function workspacePackages(metadata) {
  const members = new Set(metadata.workspace_members);
  return metadata.packages.filter((pkg) => members.has(pkg.id));
}

/**
 * Returns a list of human-readable violations found in a parsed `cargo metadata` document.
 * @param {{packages: object[], workspace_members: string[]}} metadata
 * @returns {string[]}
 */
export function findViolations(metadata) {
  const violations = [];
  for (const pkg of workspacePackages(metadata)) {
    const rule = LAYER_RULES[pkg.name];
    if (!rule) continue;
    for (const dependency of checkedDependencies(pkg)) {
      if (rule.allowOnly && !rule.allowOnly.includes(dependency)) {
        violations.push(
          `${pkg.name} must not depend on "${dependency}". ` +
            `Allowed dependencies: ${rule.allowOnly.join(", ")}.`,
        );
      }
      if (rule.forbid?.some((pattern) => matchesPattern(dependency, pattern))) {
        violations.push(
          `${pkg.name} must not depend on "${dependency}" (forbidden: ${rule.forbid.join(", ")}).`,
        );
      }
    }
  }
  return violations;
}

/** Names of workspace crates with no layer rule (treated as composition roots). */
export function unlistedWorkspaceCrates(metadata) {
  return workspacePackages(metadata)
    .filter((pkg) => !(pkg.name in LAYER_RULES))
    .map((pkg) => pkg.name);
}

function readCargoMetadata(manifestPath) {
  const args = ["metadata", "--format-version", "1", "--no-deps"];
  if (manifestPath) args.push("--manifest-path", manifestPath);
  const output = execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  return JSON.parse(output);
}

function main() {
  const metadata = readCargoMetadata(process.argv[2]);
  const violations = findViolations(metadata);
  if (violations.length > 0) {
    console.error("Layer check FAILED:");
    for (const violation of violations) console.error(`  - ${violation}`);
    console.error("See AGENTS.md section 2 and docs/ARQUITECTURA.md section 1.");
    process.exit(1);
  }
  const roots = unlistedWorkspaceCrates(metadata);
  console.log(`Layer check OK. Composition roots without limits: ${roots.join(", ") || "none"}.`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
