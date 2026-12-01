# Infernales website

Static site built with [Astro](https://astro.build), no client-side JavaScript, no analytics, no cookies and no third-party resources. Spanish is served at `/` and English at `/en/`. It is built and checked here, but **not published anywhere yet**: where to host it is the owner's decision (see `docs/PUBLICAR-RELEASE.md`).

## Commands

Run from this folder (`site/`). Use `npm`.

| Command | What it does |
|---|---|
| `npm install` | Installs the dependencies. |
| `npm run dev` | Dev server at `http://localhost:4321`. |
| `npm run build` | Type-checks (`astro check`) and builds into `dist/`. |
| `npm run preview` | Serves the built `dist/` locally. |
| `npm test` | Checks that `es.json` and `en.json` have the same keys, that the domains the site and the privacy policy list are exactly `AllowedHosts::official()`, and that the signing section only says signing is pending. |

## Layout

- `src/i18n/es.json`, `en.json`: every visible text. Both files must keep identical keys.
- `src/components/Landing.astro`: the home page (what it does, download, verification, code signing policy, FAQ). `Privacy.astro` is the privacy policy page (`/privacidad/` and `/en/privacy/`). `src/pages/` only picks the language.
- `src/styles/tokens.css`: copied from `design/tokens.css`. `site.css` holds the page styles.
- `src/site.ts`: repository and releases URLs, and the app version (read from `app/src-tauri/tauri.conf.json`, so it never goes stale). `SITE_URL` is still a placeholder until the site has an address.
- `public/captura-biblioteca.png`: a real screenshot of the app (a copy of `docs/capturas/biblioteca.png`).

## Rules this site follows

- The download button points to `/releases`, never to `/releases/latest`: GitHub leaves prereleases out of "latest".
- The privacy policy is section 5 of `docs/FIRMA-DE-CODIGO.md`. If the list of domains changes, change it in the same commit in the README, the app (`network-domains.ts`) and here.
- The "Code signing policy" section only says that signing is pending approval. The real attribution goes in only after SignPath approves the project (`docs/FIRMA-DE-CODIGO.md`, section 7).

## Pending

- Own `.woff2` fonts (latin subset); today the site uses system font stacks.
- Choose where to host it and set the real `SITE_URL` in `src/site.ts` and `site` in `astro.config.mjs`.
