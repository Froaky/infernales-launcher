import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const load = (name) =>
  JSON.parse(readFileSync(new URL(`../src/i18n/${name}.json`, import.meta.url), "utf8"));

/** Flattens a JSON value into `{ "a.b[0].c": "text" }`, one entry per leaf. */
function flatten(value, prefix = "", out = {}) {
  if (typeof value === "string") {
    out[prefix] = value;
  } else if (Array.isArray(value)) {
    value.forEach((item, i) => flatten(item, `${prefix}[${i}]`, out));
  } else {
    for (const [key, item] of Object.entries(value)) {
      flatten(item, prefix ? `${prefix}.${key}` : key, out);
    }
  }
  return out;
}

const es = flatten(load("es"));
const en = flatten(load("en"));

test("es.json and en.json define exactly the same keys", () => {
  const esKeys = Object.keys(es);
  const enKeys = Object.keys(en);
  assert.deepEqual(esKeys.filter((key) => !(key in en)), [], "keys missing from en.json");
  assert.deepEqual(enKeys.filter((key) => !(key in es)), [], "keys missing from es.json");
});

test("no translation is empty", () => {
  for (const [name, table] of [["es", es], ["en", en]]) {
    for (const [key, text] of Object.entries(table)) {
      assert.notEqual(text.trim(), "", `${name}.json: ${key} is empty`);
    }
  }
});
