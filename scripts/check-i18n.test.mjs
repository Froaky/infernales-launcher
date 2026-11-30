import assert from "node:assert/strict";
import { test } from "node:test";
import { compareTranslations, flattenKeys } from "./check-i18n.mjs";

test("flattens nested keys with dots", () => {
  const keys = flattenKeys({ a: { b: "x", c: { d: "y" } }, e: "z" });
  assert.deepEqual(keys.sort(), ["a.b", "a.c.d", "e"]);
});

test("accepts files with the same keys in any order", () => {
  const es = { home: { play: "Jugar" }, quit: "Salir" };
  const en = { quit: "Quit", home: { play: "Play" } };
  assert.deepEqual(compareTranslations(es, en), []);
});

test("reports a key missing in English", () => {
  const problems = compareTranslations({ a: "1", b: "2" }, { a: "1" });
  assert.deepEqual(problems, ['"b" is in es.json but missing in en.json']);
});

test("reports a key missing in Spanish", () => {
  const problems = compareTranslations({ a: "1" }, { a: "1", nested: { c: "3" } });
  assert.deepEqual(problems, ['"nested.c" is in en.json but missing in es.json']);
});

test("treats a leaf in one file and an object in the other as different", () => {
  assert.equal(compareTranslations({ a: "1" }, { a: { b: "1" } }).length, 2);
});
