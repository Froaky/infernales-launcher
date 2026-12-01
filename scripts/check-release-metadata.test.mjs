import assert from "node:assert/strict";
import { test } from "node:test";
import { findProblems, PRODUCT_NAME, readWorkspaceVersion } from "./check-release-metadata.mjs";

const consistent = {
  tauriConfig: { productName: PRODUCT_NAME, version: "0.1.0" },
  workspaceVersion: "0.1.0",
};

test("reads the version of [workspace.package]", () => {
  const manifest = '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "1.2.3"\nedition = "2024"\n';
  assert.equal(readWorkspaceVersion(manifest), "1.2.3");
});

test("ignores versions that belong to other sections", () => {
  const manifest = '[workspace.dependencies]\nserde = { version = "1" }\nversion = "9.9.9"\n';
  assert.equal(readWorkspaceVersion(manifest), null);
});

test("reads the version from a manifest with Windows line endings", () => {
  assert.equal(readWorkspaceVersion('[workspace.package]\r\nversion = "0.1.0"\r\n'), "0.1.0");
});

test("accepts consistent files without a tag", () => {
  assert.deepEqual(findProblems(consistent), []);
});

test("accepts a tag that matches both versions", () => {
  assert.deepEqual(findProblems({ ...consistent, tag: "v0.1.0" }), []);
});

test("accepts a pre-release tag when the versions carry the same suffix", () => {
  const versions = { tauriConfig: { ...consistent.tauriConfig, version: "0.2.0-rc.1" }, workspaceVersion: "0.2.0-rc.1" };
  assert.deepEqual(findProblems({ ...versions, tag: "v0.2.0-rc.1" }), []);
});

test("rejects a tag that differs from the files", () => {
  const problems = findProblems({ ...consistent, tag: "v0.2.0" });
  assert.equal(problems.length, 2);
});

test("rejects a tag that is not a version", () => {
  assert.equal(findProblems({ ...consistent, tag: "release-1" }).length, 1);
  assert.equal(findProblems({ ...consistent, tag: "0.1.0" }).length, 1);
});

test("rejects Tauri and Cargo versions that differ", () => {
  const problems = findProblems({ ...consistent, workspaceVersion: "0.1.1" });
  assert.equal(problems.length, 1);
  assert.match(problems[0], /0\.1\.0.*0\.1\.1/);
});

test("rejects another product name", () => {
  const problems = findProblems({ ...consistent, tauriConfig: { productName: "infernales", version: "0.1.0" } });
  assert.equal(problems.length, 1);
  assert.match(problems[0], /productName/);
});

test("reports a missing version in either file", () => {
  assert.equal(findProblems({ ...consistent, workspaceVersion: null }).length, 1);
  assert.equal(findProblems({ ...consistent, tauriConfig: { productName: PRODUCT_NAME } }).length, 1);
});
