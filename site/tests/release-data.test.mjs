import { test } from "node:test";
import assert from "node:assert/strict";
import { parseSha256Sums, pickLatestRelease } from "../scripts/release-data.mjs";

const REPOSITORY = "Froaky/infernales-launcher";
const HASH = "50c10dca9b9409414b3f8e4e4ea7d7dc567dbf35b33bb0a75dcd6aee44c67343";

/** A release as the GitHub API describes it, with only what the site reads. */
function release(tag, overrides = {}) {
  const version = tag.slice(1);
  return {
    tag_name: tag,
    draft: false,
    prerelease: true,
    published_at: "2026-12-01T15:43:50Z",
    assets: [
      { name: `Infernales_${version}_x64-setup.exe`, size: 2_061_054, browser_download_url: "https://evil.example/a.exe" },
      { name: "SHA256SUMS", size: 194 },
      { name: `Infernales_${version}_sbom.cdx.json`, size: 1_000 },
    ],
    ...overrides,
  };
}

test("reads the hashes of a SHA256SUMS file, with or without the binary marker", () => {
  const hashes = parseSha256Sums(`${HASH}  Infernales_0.5.0_x64-setup.exe\n${"a".repeat(64)} *other.json\nnot a hash line\n`);

  assert.equal(hashes.get("Infernales_0.5.0_x64-setup.exe"), HASH);
  assert.equal(hashes.get("other.json"), "a".repeat(64));
  assert.equal(hashes.size, 2);
});

test("picks the newest published release, prereleases included", () => {
  const older = release("v0.4.0", { published_at: "2026-11-01T00:00:00Z", prerelease: false });
  const newer = release("v0.5.0");

  const picked = pickLatestRelease([older, newer], REPOSITORY);

  assert.equal(picked.release.version, "0.5.0");
  assert.equal(picked.release.prerelease, true);
  assert.equal(picked.release.installerBytes, 2_061_054);
});

test("builds the addresses from the repository and the tag, never from the API answer", () => {
  const picked = pickLatestRelease([release("v0.5.0")], REPOSITORY);

  assert.equal(
    picked.release.installerUrl,
    "https://github.com/Froaky/infernales-launcher/releases/download/v0.5.0/Infernales_0.5.0_x64-setup.exe",
  );
  assert.equal(picked.sumsUrl, "https://github.com/Froaky/infernales-launcher/releases/download/v0.5.0/SHA256SUMS");
  assert.equal(picked.release.releaseUrl, "https://github.com/Froaky/infernales-launcher/releases/tag/v0.5.0");
});

test("skips drafts, unpublished releases and releases without an installer or SHA256SUMS", () => {
  const draft = release("v0.9.0", { draft: true });
  const unpublished = release("v0.8.0", { published_at: null });
  const noSums = release("v0.7.0", { assets: [{ name: "Infernales_0.7.0_x64-setup.exe", size: 1 }] });
  const noInstaller = release("v0.6.0", { assets: [{ name: "SHA256SUMS", size: 1 }] });
  const good = release("v0.5.0", { published_at: "2026-10-01T00:00:00Z" });

  const picked = pickLatestRelease([draft, unpublished, noSums, noInstaller, good], REPOSITORY);

  assert.equal(picked.release.version, "0.5.0");
});

test("ignores tags that are not a plain version", () => {
  assert.equal(pickLatestRelease([release("v0.5.0-evil/../x")], REPOSITORY), null);
});

test("answers null when there is nothing to offer", () => {
  assert.equal(pickLatestRelease([], REPOSITORY), null);
});
