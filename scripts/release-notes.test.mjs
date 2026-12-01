import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { buildReleaseNotes, extractChangelogSection } from "./release-notes.mjs";

const CHANGELOG = `# Registro

## [Sin publicar]

- algo futuro

## [0.5.0] - 2026-12-01

Texto de la versión.

### Agregado

- una cosa

## [0.4.0] - 2026-11-01

- vieja
`;

test("extracts only the section of the requested version", () => {
  const section = extractChangelogSection(CHANGELOG, "0.5.0");
  assert.match(section, /^Texto de la versión\./);
  assert.match(section, /- una cosa$/);
  assert.doesNotMatch(section, /algo futuro|vieja/);
});

test("fails when the version has no section", () => {
  assert.throws(() => extractChangelogSection(CHANGELOG, "0.6.0"), /no section/);
});

test("treats the dots of the version literally", () => {
  assert.throws(() => extractChangelogSection("## [0x5x0] - 2026-12-01\n- a\n", "0.5.0"), /no section/);
});

test("fails when the section is empty", () => {
  const empty = "## [0.5.0] - 2026-12-01\n\n## [0.4.0] - 2026-11-01\n- x\n";
  assert.throws(() => extractChangelogSection(empty, "0.5.0"), /empty/);
});

test("the unsigned notes explain the warning, the verification and the requirements in both languages", () => {
  const notes = buildReleaseNotes({ version: "0.5.0", changelog: CHANGELOG });
  assert.match(notes, /todavía no está firmado/);
  assert.match(notes, /editor desconocido/);
  assert.match(notes, /VERIFICAR-RELEASE\.md/);
  assert.match(notes, /SHA256/);
  assert.match(notes, /Windows 10 u 11 de 64 bits/);
  assert.match(notes, /not signed yet/);
  assert.match(notes, /64-bit Windows 10 or 11/);
  assert.match(notes, /not an official Minecraft product/);
  assert.ok(notes.indexOf("Texto de la versión.") < notes.indexOf("todavía no está firmado"));
});

test("the signed notes do not say the installer is unsigned", () => {
  const notes = buildReleaseNotes({ version: "0.5.0", changelog: CHANGELOG, signed: true });
  assert.match(notes, /está firmado/);
  assert.doesNotMatch(notes, /todavía no está firmado|not signed yet/);
});

test("the real changelog has a section for the version in tauri.conf.json", () => {
  const { version } = JSON.parse(readFileSync("app/src-tauri/tauri.conf.json", "utf8"));
  assert.doesNotThrow(() => buildReleaseNotes({ version, changelog: readFileSync("CHANGELOG.md", "utf8") }));
});
