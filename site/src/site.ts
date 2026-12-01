import tauriConfig from "../../app/src-tauri/tauri.conf.json";

/** Public address of the site, used for canonical and hreflang links. Placeholder until the owner chooses where to host it. */
export const SITE_URL = "https://infernales.example";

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

/** Name of the installer the verification section uses as its example. */
export const EXAMPLE_INSTALLER = `Infernales_${APP_VERSION}_x64-setup.exe`;

/** Example, not real, shortened hash shown in the verification section. */
export const EXAMPLE_HASH = "3B7E…C91A";
