import { defineConfig } from "astro/config";

// Fully static output, no integrations: the site ships no client framework.
export default defineConfig({
  site: "https://infernales.example",
  output: "static",
  compressHTML: true,
  build: { inlineStylesheets: "auto" },
});
