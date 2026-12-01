// Writes `src/data/latest-release.json`: the newest published release, for the download button.
//
//   node scripts/latest-release.mjs
//
// The publishing workflow runs it before building the site. It is not part of `npm run build`,
// so a build on a computer without network (or on a fork) still works and the download section
// falls back to the page of all the releases. When GitHub cannot be read, the file is removed
// instead of left out of date.

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parseSha256Sums, pickLatestRelease } from "./release-data.mjs";

const REPOSITORY = process.env.GITHUB_REPOSITORY ?? "Froaky/infernales-launcher";
const OUTPUT = fileURLToPath(new URL("../src/data/latest-release.json", import.meta.url));

/** Reads a GitHub address, with the token of the workflow when there is one. */
async function get(url) {
  const headers = { "User-Agent": "infernales-site-build", Accept: "application/vnd.github+json" };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const response = await fetch(url, { headers, signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw new Error(`${url} answered ${response.status}`);
  return response;
}

async function main() {
  rmSync(OUTPUT, { force: true });
  const releases = await (await get(`https://api.github.com/repos/${REPOSITORY}/releases?per_page=30`)).json();
  const picked = pickLatestRelease(releases, REPOSITORY);
  if (!picked) {
    console.log("No published release with an installer and SHA256SUMS: the site links to the releases page.");
    return;
  }

  const sums = parseSha256Sums(await (await get(picked.sumsUrl)).text());
  const sha256 = sums.get(picked.release.installerName);
  if (!sha256) throw new Error(`SHA256SUMS does not list ${picked.release.installerName}`);

  mkdirSync(new URL("../src/data/", import.meta.url), { recursive: true });
  writeFileSync(OUTPUT, `${JSON.stringify({ ...picked.release, sha256 }, null, 2)}\n`);
  console.log(`Latest release: ${picked.release.version} (${picked.release.installerName}), sha256 ${sha256}`);
}

main().catch((error) => {
  // Not fatal: the site is still published, with the generic download button.
  console.warn(`Could not read the latest release: ${error.message}`);
});
