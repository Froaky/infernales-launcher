import assert from "node:assert/strict";
import { test } from "node:test";
import { findViolations, unlistedWorkspaceCrates } from "./check-layers.mjs";

function metadataOf(crates) {
  return {
    workspace_members: crates.map((c) => c.name),
    packages: crates.map((c) => ({
      id: c.name,
      name: c.name,
      dependencies: (c.deps ?? []).map(([name, kind = null]) => ({ name, kind })),
    })),
  };
}

const healthy = [
  { name: "launcher-domain", deps: [["thiserror"], ["serde"]] },
  { name: "launcher-app", deps: [["launcher-domain"], ["thiserror"], ["tokio", "dev"]] },
  { name: "launcher-infra", deps: [["launcher-app"], ["launcher-domain"], ["reqwest"]] },
  { name: "launcher-cli", deps: [["launcher-infra"], ["launcher-app"], ["tokio"]] },
];

test("accepts the intended layering", () => {
  assert.deepEqual(findViolations(metadataOf(healthy)), []);
});

test("rejects an infrastructure crate in the domain", () => {
  const broken = structuredClone(healthy);
  broken[0].deps.push(["reqwest"]);
  const violations = findViolations(metadataOf(broken));
  assert.equal(violations.length, 1);
  assert.match(violations[0], /launcher-domain must not depend on "reqwest"/);
});

test("rejects the domain depending on the app layer", () => {
  const broken = structuredClone(healthy);
  broken[0].deps.push(["launcher-app"]);
  assert.equal(findViolations(metadataOf(broken)).length, 1);
});

test("rejects infrastructure in the app layer", () => {
  const broken = structuredClone(healthy);
  broken[1].deps.push(["launcher-infra"]);
  assert.match(findViolations(metadataOf(broken))[0], /launcher-app must not depend on "launcher-infra"/);
});

test("ignores dev-dependencies", () => {
  const withDev = structuredClone(healthy);
  withDev[0].deps.push(["tokio", "dev"]);
  assert.deepEqual(findViolations(metadataOf(withDev)), []);
});

test("rejects build-dependencies that break the rule", () => {
  const broken = structuredClone(healthy);
  broken[0].deps.push(["cc", "build"]);
  assert.equal(findViolations(metadataOf(broken)).length, 1);
});

test("infra must not depend on tauri or the cli", () => {
  const broken = structuredClone(healthy);
  broken[2].deps.push(["tauri"], ["tauri-plugin-shell"], ["launcher-cli"]);
  assert.equal(findViolations(metadataOf(broken)).length, 3);
});

test("composition roots may depend on everything", () => {
  const withTauri = [...healthy, { name: "infernales-app", deps: [["tauri"], ["launcher-infra"]] }];
  assert.deepEqual(findViolations(metadataOf(withTauri)), []);
  assert.deepEqual(unlistedWorkspaceCrates(metadataOf(withTauri)), ["launcher-cli", "infernales-app"]);
});

test("ignores packages that are not workspace members", () => {
  const metadata = metadataOf(healthy);
  metadata.packages.push({
    id: "external",
    name: "launcher-domain",
    dependencies: [{ name: "reqwest", kind: null }],
  });
  assert.deepEqual(findViolations(metadata), []);
});
