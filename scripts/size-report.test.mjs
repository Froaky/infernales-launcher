import assert from "node:assert/strict";
import { test } from "node:test";
import { BUDGETS, buildReport, judge } from "./size-report.mjs";

test("reports unmeasured when nothing was built", () => {
  assert.equal(judge(null, 1000), "unmeasured");
});

test("accepts sizes within the budget and within the 5% tolerance", () => {
  assert.equal(judge(1000, 1000), "ok");
  assert.equal(judge(1050, 1000), "ok");
});

test("rejects sizes more than 5% over the budget", () => {
  assert.equal(judge(1051, 1000), "over");
});

test("an all-unmeasured report is not a failure", () => {
  const { lines, failed } = buildReport({});
  assert.equal(failed, false);
  assert.equal(lines.length, Object.keys(BUDGETS).length);
  assert.ok(lines.every((line) => line.includes("not measured")));
});

test("a report fails when one measurement is over budget", () => {
  const { failed } = buildReport({ executable: BUDGETS.executable.bytes * 2 });
  assert.equal(failed, true);
});
