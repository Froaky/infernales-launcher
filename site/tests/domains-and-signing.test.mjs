import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const load = (name) =>
  JSON.parse(readFileSync(new URL(`../src/i18n/${name}.json`, import.meta.url), "utf8"));
const rustSource = readFileSync(
  new URL("../../crates/launcher-domain/src/network.rs", import.meta.url),
  "utf8",
);

/** The domains of `OFFICIAL_HOSTS` in the Rust source: the closed list the launcher enforces. */
function officialHosts() {
  const list = /const OFFICIAL_HOSTS: &\[&str\] = &\[([\s\S]*?)\];/.exec(rustSource)?.[1] ?? "";
  return [...list.matchAll(/"([^"]+)"/g)].map((match) => match[1]).sort();
}

const HOST = /[a-z0-9-]+(?:\.[a-z0-9-]+)+/g;

for (const lang of ["es", "en"]) {
  const messages = load(lang);

  test(`${lang}: the domain table of the site lists exactly the hosts the launcher allows`, () => {
    const hosts = messages.verify.domains.flatMap((row) => row.hosts.match(HOST) ?? []);
    assert.ok(officialHosts().length > 0);
    assert.deepEqual([...hosts].sort(), officialHosts());
  });

  test(`${lang}: the privacy policy names exactly the hosts the launcher allows`, () => {
    const hosts = [...messages.privacy.services.matchAll(/<code>([^<]+)<\/code>/g)].map((m) => m[1]);
    assert.deepEqual([...hosts].sort(), officialHosts());
  });

  test(`${lang}: the signing section only says that signing is pending`, () => {
    assert.equal(messages.signing.title, "Code signing policy");
    assert.equal(messages.signing.status, "Code signing is pending approval by SignPath Foundation.");
    const everything = JSON.stringify(messages);
    // The real attribution would be false until SignPath approves the project.
    assert.doesNotMatch(everything, /Free code signing provided by/i);
    assert.doesNotMatch(everything, /certificate by SignPath/i);
  });
}
