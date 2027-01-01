import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { engine, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fields, fromBits, manifestRows, results, toBits } from "./lib/fixtures.ts";
const bound = functions as unknown as Record<
  string,
  (...args: (number | number[][])[]) => number | boolean | number[][]
>;
const rows = results();
const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));
// Dated functions live in src/dated.ts under worksheet names; tests/dated.test.ts covers them.
const dated = new Set([
  "npvDated",
  "irrDated",
  "xnpv",
  "xnpvWith",
  "xirr",
  "xirrAll",
  "xnpvU",
  "xirrU",
]);
// A function that takes a callback cannot be an Excel function: lpSolveSteps is named on the Excel page.
const callback = new Set([
  "lpSolveSteps",
  // These four take and give a record of several results; the single functions that they join are in the add-in.
  "loanSummary",
  "loanCompare",
  "extraPaymentEffect",
  "savingsGoal",
]);
// F32 duplicates the f32 namespace; Ratio and I64 need bigint inputs that worksheet cells cannot carry.
function members(): string[] {
  return Object.keys(engine().f64).filter(
    (name): boolean =>
      name !== "call" &&
      !dated.has(name) &&
      !callback.has(name) &&
      !/(?:F32|Ratio|I64)$/.test(name),
  );
}
function coverage(api: object): void {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of members()) {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.equal(typeof (api as Record<string, unknown>)[name], "function", member);
    const tags = source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g"));
    assert.equal(tags?.length, 1, member);
  }
}
await test("Given the f64 API, when inspected, then every member has one custom function", (): void => {
  coverage(bound);
  for (const member of members()) {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    const missing = Object.fromEntries(
      Object.entries(bound).filter(([key]): boolean => key !== name),
    );
    assert.throws(
      (): void => {
        coverage(missing);
      },
      (error: unknown): boolean => error instanceof Error && error.message.includes(member),
      member,
    );
  }
});
function invoke(name: string, args: number[], when: number): number[] {
  const fn = bound[name];
  assert.ok(fn);
  const [a = NaN, b = NaN, c = NaN, k = NaN] = args;
  let input: (number | number[][])[] = args;
  if (name === "npv") input = [a, [args.slice(1)]];
  if (name === "irr") input = [[args]];
  if (name === "mirr") input = [[args.slice(2)], a, b];
  if (
    "annuity_pv annuity_fv perpetuity sinking_fund_payment fv pv pmt nper rate ipmt ppmt"
      .split(" ")
      .includes(name)
  )
    input = [...args, when];
  if (name === "schedule") input = args.slice(0, 3);
  if (
    "determinant inverse stationary_distribution fundamental_matrix expected_steps"
      .split(" ")
      .includes(name)
  )
    input = [a, [args.slice(1)]];
  if (name === "solve") input = [a, [args.slice(1, 1 + a * a)], [args.slice(1 + a * a)]];
  if (name === "add") input = [a, b, [args.slice(2, 2 + a * b)], [args.slice(2 + a * b)]];
  if (name === "multiply") input = [a, b, c, [args.slice(3, 3 + a * b)], [args.slice(3 + a * b)]];
  if (name === "power") input = [a, [args.slice(2)], b];
  if (name === "is_row_stochastic") input = [a, [args.slice(2)], b];
  if (name === "distribution_after")
    input = [a, [args.slice(2, 2 + a * a)], [args.slice(2 + a * a)], b];
  if (name === "absorption_probabilities")
    input = [a, b, [args.slice(2, 2 + a * a)], [args.slice(2 + a * a)]];
  return output(fn(...input), name, k);
}
function output(value: number | boolean | number[][], name: string, k: number): number[] {
  if (typeof value === "boolean") return [Number(value)];
  if (typeof value === "number") return [value];
  if (name !== "schedule") return value.flat();
  const period = value[k - 1];
  assert.ok(period);
  return period.slice(1);
}
await test("Given fixtures and native R lines, when bound functions run, then bits or Excel errors match", (): void => {
  const fixtures = fields(new URL("../../tests/fixtures/finite.tsv", import.meta.url)).slice(1);
  assert.equal(fixtures.length, manifestRows("finite.tsv"));
  assert.equal(
    fields(new URL("../../tests/fixtures/finite_f32.tsv", import.meta.url)).length - 1,
    manifestRows("finite_f32.tsv"),
  );
  assert.equal(rows.length, fixtures.length);
  const byId = new Map(
    fixtures.map((f): [string, string[]] => [`${String(f[0])}:${String(f[1])}`, f]),
  );
  let replayed = 0;
  for (const [, , name, id, when, args, status, bits] of rows) {
    assert.ok(name && id && when && args && status && bits);
    const fixture = byId.get(`${name}:${id}`);
    assert.ok(fixture, `${name} case ${id}`);
    byId.delete(`${name}:${id}`);
    const input = args === "-" ? [] : args.split(",").map(fromBits);
    const text = fixture[3];
    assert.ok(text);
    assert.deepEqual(input, text.replaceAll("inf", "Infinity").split(",").map(Number));
    assert.equal(when, fixture[2] === "begin" ? "1" : "0");
    assert.equal(typeof bound[name], "function", `missing custom function: ${name}`);
    const label = `${name} case ${id}`;
    if (status === "0") {
      assert.notEqual(bits, "-", label);
      assert.deepEqual(invoke(name, input, Number(when)).map(toBits), bits.split(","), label);
    } else {
      assert.equal(bits, "-", label);
      assert.throws(
        (): void => {
          invoke(name, input, Number(when));
        },
        (error: unknown): boolean =>
          error instanceof Error &&
          "code" in error &&
          error.code === (["1", "4"].includes(status) ? "#NUM!" : "#VALUE!"),
        label,
      );
    }
    replayed++;
  }
  assert.equal(byId.size, 0);
  assert.equal(replayed, rows.length);
  assert.deepEqual(
    new Set(rows.map((row): string | undefined => row[2])),
    // The 8 bond and day count functions have their own replay in bonds.test.ts.
    new Set(engine().functionNames.slice(0, 42)),
  );
  console.log(`Excel replay: ${String(replayed)} f64 R lines with equal bits or mapped errors`);
});
await test("Given integer and timing boundaries, when dispatched, then invalid inputs map to NUM", (): void => {
  for (const value of [NaN, Infinity, -1, 0, 1.5, 4294967296]) {
    for (const run of [
      (): unknown => functions.straight_line(100, 0, value),
      (): unknown => functions.compound_amount(100, 0.05, value, 1),
      (): unknown => functions.effective_rate(0.05, value),
      (): unknown => functions.nominal_rate(0.05, value),
      (): unknown => functions.declining_balance(100, 0, 2, value),
      (): unknown => functions.double_declining_balance(100, 0, 2, value),
      (): unknown => functions.sum_of_years_digits(100, 0, 2, value),
    ])
      assert.throws(run, { code: "#NUM!" });
  }
  for (const value of [NaN, Infinity, -1, 0.5, 2]) {
    assert.throws((): unknown => functions.annuity_pv(0, 1, 1, value), { code: "#NUM!" });
  }
  assert.equal(
    functions.npv(0.1, [
      [1, 2],
      [3, 4],
    ]),
    engine().f64.npv(0.1, [1, 2, 3, 4]),
  );
});
