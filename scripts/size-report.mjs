#!/usr/bin/env node
// Compares build sizes with the budgets of docs/RENDIMIENTO.md section 1.
// Anything that has not been built yet is reported as "not measured", never as an error.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const KIB = 1024;
const MIB = 1024 * KIB;

/** Regressions up to this fraction over a budget are tolerated (docs/RENDIMIENTO.md, section 1). */
export const TOLERANCE = 0.05;

/** Single source of truth for the budgets, in bytes. */
export const BUDGETS = {
  installer: { label: "Windows installer (NSIS)", bytes: 8 * MIB },
  executable: { label: "Launcher executable", bytes: 6 * MIB },
  webAssets: { label: "Initial JS + CSS (gzip)", bytes: 100 * KIB },
  fonts: { label: "Fonts (.woff2)", bytes: 150 * KIB },
};

const RELEASE_DIRECTORY = "target/release";
const INSTALLER_DIRECTORY = join(RELEASE_DIRECTORY, "bundle/nsis");
const UI_DIST_DIRECTORY = "app/ui/dist";
// The CLI (`infernales-cli`) is not shipped in the installer, so it is not measured.
const EXECUTABLE_NAMES = ["infernales-app.exe", "infernales-app"];

/**
 * Decides whether a measured size fits its budget.
 * @param {number | null} measured bytes, or null when nothing was built yet
 * @param {number} budget bytes
 * @returns {"unmeasured" | "ok" | "over"}
 */
export function judge(measured, budget) {
  if (measured === null) return "unmeasured";
  return measured > budget * (1 + TOLERANCE) ? "over" : "ok";
}

function listFiles(directory) {
  if (!existsSync(directory)) return [];
  return readdirSync(directory, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
}

function sumBytes(files, measure) {
  return files.length === 0 ? null : files.reduce((total, file) => total + measure(file), 0);
}

const rawSize = (file) => statSync(file).size;
const gzipSize = (file) => gzipSync(readFileSync(file), { level: 9 }).length;

function measureAll() {
  const dist = listFiles(UI_DIST_DIRECTORY);
  const executables = EXECUTABLE_NAMES.map((name) => join(RELEASE_DIRECTORY, name)).filter(existsSync);
  return {
    installer: sumBytes(listFiles(INSTALLER_DIRECTORY).filter((f) => f.endsWith(".exe")), rawSize),
    executable: sumBytes(executables.slice(0, 1), rawSize),
    webAssets: sumBytes(dist.filter((f) => /\.(js|css)$/.test(f)), gzipSize),
    fonts: sumBytes(dist.filter((f) => f.endsWith(".woff2")), rawSize),
  };
}

const formatKib = (bytes) => `${(bytes / KIB).toFixed(1)} KiB`;

/** Builds one report line per budget and tells whether any budget is exceeded. */
export function buildReport(measurements) {
  const lines = [];
  let failed = false;
  for (const [key, { label, bytes: budget }] of Object.entries(BUDGETS)) {
    const measured = measurements[key] ?? null;
    const verdict = judge(measured, budget);
    failed ||= verdict === "over";
    const value = measured === null ? "not measured" : formatKib(measured);
    lines.push(`${verdict.toUpperCase().padEnd(10)} ${label}: ${value} (budget ${formatKib(budget)})`);
  }
  return { lines, failed };
}

function main() {
  const { lines, failed } = buildReport(measureAll());
  console.log(lines.join("\n"));
  if (failed) {
    console.error(`\nSize check FAILED: a budget is exceeded by more than ${TOLERANCE * 100}%.`);
    console.error("Record a decision in docs/decisiones/ or reduce the size (docs/RENDIMIENTO.md).");
    process.exit(1);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
