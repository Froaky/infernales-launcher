#!/usr/bin/env node
// Development check of the recipes in `recipes/` against Modrinth: every mod must exist, and
// must have versions for Fabric on the latest Minecraft releases.
//
// It USES THE NETWORK, so it is not part of `just check` and CI does not run it. Run it by hand
// before adding or changing a recipe, and now and then to find a mod that was removed:
//
//   node scripts/check-recipes.mjs [--releases 3]
//
// It sends the same `User-Agent` as the launcher (docs/RECETAS.md) and makes about
// `1 + mods x (releases + 1)` requests, far below Modrinth's limit of 300 per minute.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const RECIPES_DIRECTORY = "recipes";
const API = "https://api.modrinth.com/v2";
const USER_AGENT = "infernales-launcher/0.1.0 (github.com/Froaky/infernales-launcher)";
const LOADER = "fabric";
const DEFAULT_RELEASES = 3;
const SLUG = /^[a-z0-9_-]{3,64}$/;

/** The problems of one recipe file's structure, without any request. */
export function validateRecipe(name, recipe) {
  const problems = [];
  const say = (text) => problems.push(`${name}: ${text}`);
  if (recipe.schema_version !== 1) say("schema_version must be 1");
  if (recipe.id !== name) say(`id "${recipe.id}" must be the file name`);
  for (const field of ["name", "description"]) {
    for (const language of ["es", "en"]) {
      if (!recipe[field]?.[language]?.trim()) say(`${field}.${language} is empty`);
    }
  }
  const mods = Array.isArray(recipe.mods) ? recipe.mods : [];
  if (mods.length < 1 || mods.length > 16) say("needs between 1 and 16 mods");
  const seen = new Set();
  for (const mod of mods) {
    if (!SLUG.test(mod.slug ?? "")) say(`bad slug "${mod.slug}"`);
    if (seen.has(mod.slug)) say(`"${mod.slug}" is listed twice`);
    seen.add(mod.slug);
    for (const language of ["es", "en"]) {
      if (!mod.reason?.[language]?.trim()) say(`${mod.slug}: reason.${language} is empty`);
    }
  }
  return problems;
}

/** Releases of Minecraft, newest first, from Modrinth's list of game versions. */
export function latestReleases(gameVersions, count) {
  return gameVersions
    .filter((entry) => entry.version_type === "release")
    .slice(0, count)
    .map((entry) => entry.version);
}

const json = (value) => encodeURIComponent(JSON.stringify(value));

/**
 * Checks every recipe against Modrinth. `fetchJson(path)` answers with the parsed JSON, or
 * `null` for a `404`. Returns the report lines and whether everything is fine.
 */
export async function checkRecipes({ recipes, fetchJson, releases }) {
  const lines = [];
  let ok = true;
  const releaseNames = latestReleases((await fetchJson("/tag/game_version")) ?? [], releases);
  lines.push(`Latest Minecraft releases checked: ${releaseNames.join(", ")}`);
  for (const [name, recipe] of recipes) {
    const problems = validateRecipe(name, recipe);
    for (const problem of problems) lines.push(`FAIL ${problem}`);
    ok &&= problems.length === 0;
    for (const { slug } of recipe.mods ?? []) {
      const project = await fetchJson(`/project/${slug}`);
      if (!project) {
        lines.push(`FAIL ${name}: "${slug}" does not exist on Modrinth`);
        ok = false;
        continue;
      }
      const coverage = [];
      for (const game of releaseNames) {
        const path = `/project/${slug}/version?game_versions=${json([game])}&loaders=${json([LOADER])}&include_changelog=false`;
        const versions = (await fetchJson(path)) ?? [];
        coverage.push({ game, count: versions.length });
      }
      const covered = coverage.filter((entry) => entry.count > 0).length;
      const summary = coverage.map((entry) => `${entry.game}:${entry.count}`).join(" ");
      if (covered === 0) {
        lines.push(`FAIL ${name}: "${slug}" has no ${LOADER} version for ${releaseNames.join(", ")} (${summary})`);
        ok = false;
      } else {
        const warning = covered < coverage.length ? " (not on every release)" : "";
        lines.push(`ok   ${name}: ${slug.padEnd(20)} ${summary}${warning}`);
      }
    }
  }
  return { lines, ok };
}

function readRecipes(directory) {
  return readdirSync(directory)
    .filter((file) => file.endsWith(".json"))
    .sort()
    .map((file) => [file.replace(/\.json$/, ""), JSON.parse(readFileSync(join(directory, file), "utf8"))]);
}

async function fetchFromModrinth(path) {
  const response = await fetch(API + path, { headers: { "User-Agent": USER_AGENT } });
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`Modrinth answered ${response.status} to ${path}`);
  return response.json();
}

async function main() {
  const argument = process.argv.indexOf("--releases");
  const releases = argument > 0 ? Number(process.argv[argument + 1]) : DEFAULT_RELEASES;
  const { lines, ok } = await checkRecipes({
    recipes: readRecipes(RECIPES_DIRECTORY),
    fetchJson: fetchFromModrinth,
    releases,
  });
  for (const line of lines) console.log(line);
  if (!ok) process.exit(1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await main();
}
