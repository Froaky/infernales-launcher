import assert from "node:assert/strict";
import { test } from "node:test";
import { checkRecipes, latestReleases, validateRecipe } from "./check-recipes.mjs";

const text = (value) => ({ es: `${value} es`, en: `${value} en` });
const recipe = (mods) => ({
  schema_version: 1,
  id: "smooth",
  name: text("n"),
  description: text("d"),
  mods: mods.map((slug) => ({ slug, reason: text("r") })),
});

test("accepts a well formed recipe", () => {
  assert.deepEqual(validateRecipe("smooth", recipe(["sodium", "lithium"])), []);
});

test("reports the structure problems it can see without the network", () => {
  const broken = { ...recipe(["Sodium", "lithium", "lithium"]), id: "other", schema_version: 2 };
  broken.name.en = " ";
  const problems = validateRecipe("smooth", broken).join("\n");
  assert.match(problems, /schema_version must be 1/);
  assert.match(problems, /id "other" must be the file name/);
  assert.match(problems, /name\.en is empty/);
  assert.match(problems, /bad slug "Sodium"/);
  assert.match(problems, /"lithium" is listed twice/);
});

test("takes the newest releases and ignores snapshots", () => {
  const tags = [
    { version: "26.4-pre-2", version_type: "snapshot" },
    { version: "26.3", version_type: "release" },
    { version: "26.2", version_type: "release" },
    { version: "26.1", version_type: "release" },
  ];
  assert.deepEqual(latestReleases(tags, 2), ["26.3", "26.2"]);
});

const answers = {
  "/tag/game_version": [
    { version: "26.3", version_type: "release" },
    { version: "26.2", version_type: "release" },
  ],
  "/project/sodium": { id: "AANobbMI" },
  "/project/ghost": null,
  "/project/old": { id: "old" },
};

const fetchJson = async (path) => {
  if (path in answers) return answers[path];
  if (path.startsWith("/project/sodium/version")) return [{ id: "v" }];
  if (path.startsWith("/project/old/version")) return path.includes("26.2") ? [{ id: "v" }] : [];
  return [];
};

test("passes when every mod exists and has a version for a recent release", async () => {
  const { ok, lines } = await checkRecipes({
    recipes: [["smooth", recipe(["sodium", "old"])]],
    fetchJson,
    releases: 2,
  });
  assert.equal(ok, true);
  assert.match(lines.join("\n"), /old.*26\.3:0 26\.2:1 \(not on every release\)/);
});

test("fails for a mod that does not exist", async () => {
  const { ok, lines } = await checkRecipes({
    recipes: [["smooth", recipe(["sodium", "ghost"])]],
    fetchJson,
    releases: 2,
  });
  assert.equal(ok, false);
  assert.match(lines.join("\n"), /"ghost" does not exist on Modrinth/);
});

test("fails for a mod with no version for any recent release", async () => {
  const empty = async (path) => (path.includes("/version") ? [] : answers[path] ?? { id: "x" });
  const { ok, lines } = await checkRecipes({
    recipes: [["smooth", recipe(["sodium"])]],
    fetchJson: empty,
    releases: 2,
  });
  assert.equal(ok, false);
  assert.match(lines.join("\n"), /has no fabric version for 26\.3, 26\.2/);
});
