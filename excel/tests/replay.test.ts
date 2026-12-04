import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { engine, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fields, fromBits, results, toBits } from "./lib/fixtures.ts";
const added =
  "annuity_pv annuity_fv growing_annuity_pv perpetuity growing_perpetuity sinking_fund_payment npv irr mirr straight_line declining_balance double_declining_balance sum_of_years_digits simple_interest compound_amount continuous_amount effective_rate nominal_rate time_to_multiple".split(
    " ",
  );
const bound = functions as unknown as Record<
  string,
  (...args: (number | number[][])[]) => number | number[][]
>;
const rows = results();
const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));
await test("Given the part 2 API, when inspected, then all 19 custom functions exist", (): void => {
  for (const name of added) assert.equal(typeof bound[name], "function", name);
});
function invoke(name: string, args: number[], when: number): number[] {
  const fn = bound[name];
  assert.ok(fn);
  const [a = NaN, b = NaN, , k = NaN] = args;
  let input: (number | number[][])[] = args;
  if (name === "npv") input = [a, [args.slice(1)]];
  if (name === "irr") input = [[args]];
  if (name === "mirr") input = [[args.slice(2)], a, b];
  if (["annuity_pv", "annuity_fv", "perpetuity", "sinking_fund_payment"].includes(name))
    input = [...args, when];
  if (name === "schedule") input = args.slice(0, 3);
  const value = fn(...input);
  if (typeof value === "number") return [value];
  assert.equal(name, "schedule");
  const period = value[k - 1];
  assert.ok(period);
  return period.slice(1);
}
await test("Given fixtures and native R lines, when bound functions run, then bits or Excel errors match", (): void => {
  const fixtures = fields(new URL("../../tests/fixtures/finite.tsv", import.meta.url)).slice(1);
  assert.equal(fixtures.length, 3129);
  assert.equal(
    fields(new URL("../../tests/fixtures/finite_f32.tsv", import.meta.url)).length - 1,
    3105,
  );
  assert.equal(rows.length, fixtures.length);
  const byId = new Map(
    fixtures.map((f): [string, string[]] => [`${String(f[0])}:${String(f[1])}`, f]),
  );
  let replayed = 0;
  const unbound = new Map<string, number>();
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
    if (!Object.hasOwn(bound, name)) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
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
  assert.equal(replayed + [...unbound.values()].reduce((a, b): number => a + b, 0), rows.length);
  for (const name of added)
    assert.ok(
      fixtures.some((f): boolean => f[0] === name),
      name,
    );
  console.log(
    `Excel replay: ${String(replayed)} f64 R lines with equal bits or mapped errors; unbound ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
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
