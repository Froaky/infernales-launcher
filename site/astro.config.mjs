import { defineConfig } from "astro/config";

// Where the site is published. Today it lives on GitHub Pages, under the name of the repository.
// With a domain of its own, set SITE_ORIGIN (for example https://infernales.app) and SITE_BASE=/
// in the publishing workflow and nothing else changes: every link goes through `withBase`.
const origin = process.env.SITE_ORIGIN ?? "https://froaky.github.io";
const base = process.env.SITE_BASE ?? "/infernales-launcher";

// Fully static output, no integrations: the site ships no client framework.
export default defineConfig({
  site: origin,
  base,
  output: "static",
  compressHTML: true,
  build: { inlineStylesheets: "auto" },
});
