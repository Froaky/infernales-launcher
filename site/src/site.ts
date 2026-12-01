import tauriConfig from "../../app/src-tauri/tauri.conf.json";
import latestRelease from "./latest-release";

/** Address of the site without the folder it lives in (`astro.config.mjs`): used for canonical and hreflang links. */
export const SITE_ORIGIN: string = import.meta.env.SITE ?? "https://froaky.github.io";

/** Folder of the site on its host (`/infernales-launcher` on GitHub Pages, empty on a domain of its own). */
const BASE: string = (import.meta.env.BASE_URL ?? "/").replace(/\/+$/, "");

/** Puts the folder of the site in front of an absolute path of the site (`/logo.svg`). */
export function withBase(path: string): string {
  return `${BASE}${path.startsWith("/") ? path : `/${path}`}`;
}

/** Source repository. */
export const REPO_URL = "https://github.com/Froaky/infernales-launcher";

/**
 * Page of all the releases. Not `/releases/latest`: GitHub leaves prereleases out of "latest",
 * so that link would fail until a stable version exists.
 */
export const RELEASES_URL = `${REPO_URL}/releases`;

/** Guide to verify a release (in Spanish), as published in the repository. */
export const VERIFY_GUIDE_URL = `${REPO_URL}/blob/main/docs/VERIFICAR-RELEASE.md`;

/** Version of the app this site describes: the one in `tauri.conf.json`, so it never goes stale. */
export const APP_VERSION: string = tauriConfig.version;

/**
 * The newest published release, read from GitHub when the site is built (see
 * `scripts/latest-release.mjs`), or `null` when it was built without it: the download section
 * then falls back to the page of all the releases.
 */
export const LATEST_RELEASE = latestRelease;

/** Name of the installer the verification section uses as its example. */
export const EXAMPLE_INSTALLER = `Infernales_${APP_VERSION}_x64-setup.exe`;

/** Example, not real, shortened hash shown in the verification section. */
export const EXAMPLE_HASH = "3B7E…C91A";
