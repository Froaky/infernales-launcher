// What the site needs to know about the newest release, worked out from what GitHub answers.
// Kept free of any network access so it can be tested with plain objects.

const INSTALLER = /^Infernales_(\d+\.\d+\.\d+)_x64-setup\.exe$/;
const SHA256_LINE = /^([0-9a-f]{64}) [ *](.+)$/;

/**
 * Reads a `SHA256SUMS` file (the output of `sha256sum`) into a map from file name to hash.
 * Lines that are not a hash and a name are ignored.
 */
export function parseSha256Sums(text) {
  const hashes = new Map();
  for (const line of text.split(/\r?\n/)) {
    const match = SHA256_LINE.exec(line.trim());
    if (match) hashes.set(match[2], match[1]);
  }
  return hashes;
}

/**
 * Picks the newest published release (prereleases included: GitHub's "latest" skips them) that
 * has a Windows installer and a `SHA256SUMS` file, and says where its installer is.
 *
 * Returns the release and the address of its `SHA256SUMS`, or `null` when there is none.
 * The download address is built from the repository, the tag and the file name instead of
 * copying what the API answers, so the button can only point inside the repository's releases.
 */
export function pickLatestRelease(releases, repository) {
  const candidates = releases
    .filter((release) => !release.draft && release.published_at)
    .sort((a, b) => Date.parse(b.published_at) - Date.parse(a.published_at));

  for (const release of candidates) {
    const names = new Set((release.assets ?? []).map((asset) => asset.name));
    const installer = (release.assets ?? []).find((asset) => INSTALLER.test(asset.name));
    if (!installer || !names.has("SHA256SUMS")) continue;
    if (!/^v\d+\.\d+\.\d+$/.test(release.tag_name)) continue;

    const base = `https://github.com/${repository}/releases`;
    const download = `${base}/download/${release.tag_name}`;
    return {
      release: {
        version: INSTALLER.exec(installer.name)[1],
        prerelease: Boolean(release.prerelease),
        installerUrl: `${download}/${installer.name}`,
        installerName: installer.name,
        installerBytes: installer.size,
        releaseUrl: `${base}/tag/${release.tag_name}`,
      },
      sumsUrl: `${download}/SHA256SUMS`,
    };
  }
  return null;
}
