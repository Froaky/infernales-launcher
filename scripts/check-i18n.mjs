#!/usr/bin/env node
// Verifies that the Spanish and English translation files have exactly the same keys
// (AGENTS.md section 8, docs/decisiones/0004-idioma.md).
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const UI_DIRECTORY = "app/ui";
const I18N_DIRECTORY = join(UI_DIRECTORY, "src/lib/i18n");
const LOCALES = ["es", "en"];

/** Flattens nested objects into dotted keys: `{a: {b: 1}}` becomes `["a.b"]`. */
export function flattenKeys(value, prefix = "") {
  if (value === null || typeof value !== "object" || Array.isArray(value)) return [prefix];
  return Object.entries(value).flatMap(([key, child]) =>
    flattenKeys(child, prefix ? `${prefix}.${key}` : key),
  );
}

function missingFrom(source, target) {
  const present = new Set(target);
  return source.filter((key) => !present.has(key)).sort();
}

/**
 * Compares two translation objects and returns the problems found.
 * @returns {string[]}
 */
export function compareTranslations(es, en) {
  const esKeys = flattenKeys(es);
  const enKeys = flattenKeys(en);
  return [
    ...missingFrom(esKeys, enKeys).map((key) => `"${key}" is in es.json but missing in en.json`),
    ...missingFrom(enKeys, esKeys).map((key) => `"${key}" is in en.json but missing in es.json`),
  ];
}

const localePath = (locale) => join(I18N_DIRECTORY, `${locale}.json`);

function readLocale(locale) {
  const path = localePath(locale);
  if (!existsSync(path)) {
    console.error(`Translation file not found: ${path}`);
    process.exit(1);
  }
  try {
    return JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    console.error(`Invalid JSON in ${path}: ${error.message}`);
    process.exit(1);
  }
}

function main() {
  if (!existsSync(UI_DIRECTORY)) {
    console.warn(`i18n check skipped: ${UI_DIRECTORY} does not exist yet.`);
    return;
  }
  if (LOCALES.every((locale) => !existsSync(localePath(locale)))) {
    console.warn(`i18n check skipped: no translation files in ${I18N_DIRECTORY} yet.`);
    return;
  }
  const [es, en] = LOCALES.map(readLocale);
  const problems = compareTranslations(es, en);
  if (problems.length > 0) {
    console.error("i18n check FAILED:");
    for (const problem of problems) console.error(`  - ${problem}`);
    process.exit(1);
  }
  console.log(`i18n check OK (${flattenKeys(es).length} keys in both languages).`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
