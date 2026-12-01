// Fails when a built page links to something of the site without the folder the site is
// published in (`/logo.svg` where `/infernales-launcher/logo.svg` is needed): on GitHub Pages
// that link would be broken even though the site works locally.
//
//   node scripts/check-dist-links.mjs [base]     (base defaults to SITE_BASE or /infernales-launcher)

import { readdirSync, readFileSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

const DIST = fileURLToPath(new URL("../dist/", import.meta.url));
const base = (process.argv[2] ?? process.env.SITE_BASE ?? "/infernales-launcher").replace(/\/+$/, "");

function htmlFiles(folder) {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    return statSync(path).isDirectory() ? htmlFiles(path) : name.endsWith(".html") ? [path] : [];
  });
}

const problems = [];
if (base !== "") {
  for (const file of htmlFiles(DIST)) {
    const html = readFileSync(file, "utf8");
    for (const match of html.matchAll(/\b(?:href|src)="(\/[^"]*)"/g)) {
      const address = match[1];
      if (address.startsWith("//")) continue;
      if (address !== base && !address.startsWith(`${base}/`)) problems.push(`${file}: ${address}`);
    }
  }
}

if (problems.length > 0) {
  console.error(`Links without the site folder (${base}):\n${problems.join("\n")}`);
  process.exit(1);
}
console.log(`Every link of the site stays inside ${base || "/"}.`);
