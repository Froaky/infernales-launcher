#!/usr/bin/env node
// Builds the body of a GitHub release: the section of CHANGELOG.md for that version, followed
// by a fixed block (unsigned installer, how to verify, requirements) in Spanish and English.
// `release.yml` writes the output to a file and gives it to `gh release create`.
//
// Usage: node scripts/release-notes.mjs <version> [--signed] > notes.md
// It fails when the changelog has no section for the version, so a release can never go out
// with empty notes.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const CHANGELOG = "CHANGELOG.md";
const VERIFY_DOCUMENT = "https://github.com/Froaky/infernales-launcher/blob/main/docs/VERIFICAR-RELEASE.md";

const REQUIREMENTS_ES =
  "- **Requisitos:** Windows 10 u 11 de 64 bits y conexión a internet para bajar el juego (Infernales no lo incluye: lo baja de los servidores oficiales de Mojang).\n" +
  "- Instala solo para tu usuario, sin permisos de administrador. Desinstalar no borra tus mundos.";

const REQUIREMENTS_EN =
  "- **Requirements:** 64-bit Windows 10 or 11 and an internet connection to download the game (Infernales does not include it: it downloads it from Mojang's official servers).\n" +
  "- It installs for your user only, with no administrator rights. Uninstalling does not delete your worlds.\n" +
  "- The list of changes of this version is above, in Spanish.";

const UNSIGNED_ES =
  "- **El instalador todavía no está firmado.** Windows (SmartScreen) va a avisar de un \"editor desconocido\": es lo esperado, porque la firma de código se está gestionando. Por eso conviene comprobar que el archivo es el original: bajá `SHA256SUMS` junto al instalador y verificá el SHA256 y la atestación de procedencia de GitHub. Los pasos están en " +
  `[\`docs/VERIFICAR-RELEASE.md\`](${VERIFY_DOCUMENT}).`;

const SIGNED_ES =
  "- **El instalador está firmado.** Aun así podés comprobar el SHA256 y la atestación de procedencia de GitHub: los pasos están en " +
  `[\`docs/VERIFICAR-RELEASE.md\`](${VERIFY_DOCUMENT}).`;

const UNSIGNED_EN =
  "- **The installer is not signed yet.** Windows (SmartScreen) will warn about an \"unknown publisher\". That is expected: code signing is still being arranged. So please check that the file is the original: download `SHA256SUMS` next to the installer and verify the SHA256 and GitHub's build provenance attestation. The steps are in " +
  `[\`docs/VERIFICAR-RELEASE.md\`](${VERIFY_DOCUMENT}) (in Spanish; the commands are the same).`;

const SIGNED_EN =
  "- **The installer is signed.** You can still check the SHA256 and GitHub's build provenance attestation: see " +
  `[\`docs/VERIFICAR-RELEASE.md\`](${VERIFY_DOCUMENT}) (in Spanish; the commands are the same).`;

const TRADEMARK =
  "*Infernales is not an official Minecraft product; it is not approved by or associated with Mojang or Microsoft. / " +
  "Infernales no es un producto oficial de Minecraft: no está aprobado por Mojang ni por Microsoft, ni asociado a ellos.*";

/**
 * Returns the text of the changelog section `## [version] - date` (without its heading).
 * @param {string} changelog contents of CHANGELOG.md
 * @param {string} version the version without the leading "v", for example "0.5.0"
 * @returns {string} the trimmed section
 * @throws {Error} when the section is missing or has no content
 */
export function extractChangelogSection(changelog, version) {
  const lines = changelog.split(/\r?\n/);
  const escaped = version.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const heading = new RegExp(`^## \\[${escaped}\\](?: - \\d{4}-\\d{2}-\\d{2})?\\s*$`);
  const start = lines.findIndex((line) => heading.test(line));
  if (start === -1) throw new Error(`${CHANGELOG} has no section "## [${version}] - YYYY-MM-DD".`);
  const end = lines.findIndex((line, index) => index > start && /^## /.test(line));
  const body = lines.slice(start + 1, end === -1 ? undefined : end).join("\n").trim();
  if (body === "") throw new Error(`The section of ${version} in ${CHANGELOG} is empty.`);
  return body;
}

/**
 * Builds the whole release body.
 * @param {{version: string, changelog: string, signed?: boolean}} input
 * @returns {string} Markdown, ending with a newline
 * @throws {Error} when the changelog has no section for the version
 */
export function buildReleaseNotes({ version, changelog, signed = false }) {
  const section = extractChangelogSection(changelog, version);
  const spanish = `---\n\n### Antes de instalar\n\n${signed ? SIGNED_ES : UNSIGNED_ES}\n${REQUIREMENTS_ES}`;
  const english = `### Before you install (English)\n\n${signed ? SIGNED_EN : UNSIGNED_EN}\n${REQUIREMENTS_EN}`;
  return `${section}\n\n${spanish}\n\n${english}\n\n---\n\n${TRADEMARK}\n`;
}

function main() {
  const args = process.argv.slice(2);
  const signed = args.includes("--signed");
  const version = args.find((arg) => !arg.startsWith("--"))?.replace(/^v/, "");
  if (!version) {
    console.error("Usage: node scripts/release-notes.mjs <version> [--signed]");
    process.exit(2);
  }
  try {
    process.stdout.write(buildReleaseNotes({ version, changelog: readFileSync(CHANGELOG, "utf8"), signed }));
  } catch (problem) {
    console.error(`FAIL ${problem.message}`);
    process.exit(1);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
