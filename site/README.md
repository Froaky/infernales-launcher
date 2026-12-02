# Infernales website

Static site built with [Astro](https://astro.build), no client-side JavaScript, no analytics, no cookies and no third-party resources. Spanish is served at `/` and English at `/en/`. It is published on GitHub Pages at <https://froaky.github.io/infernales-launcher/> by `.github/workflows/pages.yml`.

## How it is published

- Every push to `main` that changes `site/` (or `app/src-tauri/tauri.conf.json`) publishes it again, and so does publishing, editing or deleting a release: the download button points to the newest release and shows the SHA256 of its installer. A release event runs on the tag, which the `github-pages` environment does not let publish, so that run only starts the same workflow on `main`.
- Before building, the workflow runs `scripts/latest-release.mjs`, which reads the releases from GitHub and writes `src/data/latest-release.json` (not in the repository). Without that file, for example in a local `npm run build`, the download section links to the page of all the releases. `scripts/release-data.mjs` holds the choice logic, tested in `tests/`. The address of the installer is built from the repository, the tag and the file name, never copied from the API answer.
- Under GitHub Pages the site lives in a folder (`/infernales-launcher`). Every link of the site goes through `withBase` (`src/site.ts`) and `scripts/check-dist-links.mjs` fails the publication if one does not.
- **Moving it to a domain of its own** (for example `infernales.app`): add a `public/CNAME` file with the domain, point its DNS to GitHub Pages, and set the repository variables `SITE_ORIGIN` (`https://infernales.app`) and `SITE_BASE` (`/`). Nothing else changes.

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
- `src/site.ts`: repository and releases URLs, `withBase`, the app version (read from `app/src-tauri/tauri.conf.json`, so it never goes stale) and the newest release (`LATEST_RELEASE`, from `src/latest-release.ts`). The address of the site comes from `astro.config.mjs` (`SITE_ORIGIN` and `SITE_BASE`).
- `public/captura-biblioteca.png`: a real screenshot of the app (a copy of `docs/capturas/biblioteca.png`).

## Rules this site follows

- The download button points straight to the installer of the newest release, prereleases included (never to `/releases/latest`: GitHub leaves prereleases out of "latest"), and falls back to `/releases` when the release cannot be read at build time.
- The privacy policy is section 5 of `docs/FIRMA-DE-CODIGO.md`. If the list of domains changes, change it in the same commit in the README, the app (`network-domains.ts`) and here.
- The "Code signing policy" section only says that signing is pending approval. The real attribution goes in only after SignPath approves the project (`docs/FIRMA-DE-CODIGO.md`, section 7).

## Pending

- Own `.woff2` fonts (latin subset); today the site uses system font stacks.
- A domain of its own (see "How it is published"); check the name `infernales` on GitHub, domains and INPI first.
