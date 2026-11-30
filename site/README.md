# Infernales website

Static site built with [Astro](https://astro.build), almost no client-side JavaScript, no analytics, no cookies and no third-party resources. Spanish is served at `/` and English at `/en/`.

## Commands

Run from this folder (`site/`). Use `npm`.

| Command | What it does |
|---|---|
| `npm install` | Installs the dependencies. |
| `npm run dev` | Dev server at `http://localhost:4321`. |
| `npm run build` | Type-checks (`astro check`) and builds into `dist/`. |
| `npm run preview` | Serves the built `dist/` locally. |
| `npm test` | Checks that `es.json` and `en.json` have exactly the same keys. |

## Layout

- `src/i18n/es.json`, `en.json`: every visible text. Both files must keep identical keys.
- `src/components/Landing.astro`: the whole page; `src/pages/` only picks the language.
- `src/styles/tokens.css`: copied from `design/tokens.css`. `site.css` holds the page styles.
- `src/site.ts`: public URL, repository URL and example hash (placeholders for now).

## Pending

- Own `.woff2` fonts (latin subset); today the site uses system font stacks.
- Replace the CSS app preview with real screenshots.
- Set the real `SITE_URL` and `REPO_URL` in `src/site.ts`.
