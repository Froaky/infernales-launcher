/** What the site shows about the newest release: its installer, where to get it and its hash. */
export interface LatestRelease {
  /** Version without the leading `v`, for example `0.5.0`. */
  version: string;
  /** Whether GitHub marks it as a prerelease. */
  prerelease: boolean;
  /** Direct address of the Windows installer. */
  installerUrl: string;
  /** Name of the installer file. */
  installerName: string;
  /** Size of the installer in bytes. */
  installerBytes: number;
  /** SHA256 of the installer, in lowercase hexadecimal, as published in `SHA256SUMS`. */
  sha256: string;
  /** Page of this release on GitHub. */
  releaseUrl: string;
}

// `scripts/latest-release.mjs` writes this file when the site is published. It is not in the
// repository (it would be out of date at once), so the glob tolerates its absence.
const files = import.meta.glob<LatestRelease>("./data/latest-release.json", {
  eager: true,
  import: "default",
});

/** The newest release, or `null` when the site was built without reading GitHub. */
const latestRelease: LatestRelease | null = Object.values(files)[0] ?? null;

export default latestRelease;
