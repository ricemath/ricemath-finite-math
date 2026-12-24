import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";
import { fields } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
setEngine(await load(await readFile(path)));
type Fn = (...args: number[]) => (number | string)[][];
const table = uncertain as unknown as Record<string, Fn>;
const plainTable = plain as unknown as Record<string, (...args: number[]) => number>;
function close(actual: number, expected: number, what: string): void {
  assert.ok(
    Math.abs(actual - expected) <= Math.max(1e-9 * Math.abs(expected), 1e-12),
    `${what}: ${String(actual)} vs ${String(expected)}`,
  );
}
/** Plain arguments in the order of the Excel function, from the reference row. */
function plainArgs(fn: string, extra: string, reals: number[]): number[] {
  const e = Object.fromEntries(
    extra
      .split(",")
      .filter(Boolean)
      .map((p): [string, number] => {
        const [k, v] = p.split("=");
        return [k ?? "", Number(v)];
      }),
  );
  const when = e["when"] ?? 0;
  const [a = 0, b = 0, c = 0, d = 0] = reals;
  switch (fn) {
    case "ipmt":
    case "ppmt":
      return [a, e["per"] ?? 0, b, c, d, when];
    case "compound_amount":
      return [a, b, e["m"] ?? 0, c];
    case "effective_rate":
    case "nominal_rate":
      return [a, e["m"] ?? 0];
    case "sum_of_years_digits":
      return [a, b, e["life"] ?? 0, e["period"] ?? 0];
    case "fv":
    case "pv":
    case "pmt":
    case "nper":
    case "rate":
      return [...reals, when];
    default:
      return reals;
  }
}
await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  const rows = fields(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url));
  let checked = 0;
  const warn = console.warn;
  console.warn = (): void => undefined;
  for (const [fn = "", extra = "", v = "", s = "", , sd = ""] of rows.slice(1)) {
    const reals = v.split(",").map(Number);
    const devs = s.split(",").map(Number);
    const args = plainArgs(fn, extra, reals);
    const result = (table[`${fn}_u`] as Fn)(...args, ...devs)[0] as (number | string)[];
    assert.equal(result.length, 3, fn);
    assert.ok(
      Object.is(result[0], (plainTable[fn] as (...a: number[]) => number)(...args)),
      `${fn}: value has the bits of the plain call`,
    );
    close(result[1] as number, Number(sd), `${fn} std_dev`);
    checked++;
  }
  console.warn = warn;
  assert.ok(checked >= 40, `rows ${String(checked)}`);
});
await test("Given empty or zero deviations, when run, then std_dev is 0 and the note is empty", (): void => {
  const empty = uncertain.pmt_u(0.01, 12, 1000, 0, 0, 0, 0, 0, 0)[0];
  assert.deepEqual(empty, [plain.pmt(0.01, 12, 1000, 0, 0), 0, ""]);
  const blank = (uncertain.pmt_u as unknown as (...a: unknown[]) => unknown[][])(
    0.01,
    12,
    1000,
    0,
    0,
    undefined,
    "",
    undefined,
    undefined,
  )[0];
  assert.deepEqual(blank, empty);
});
await test("Given a bad deviation, when run, then the error names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): void => {
      uncertain.pmt_u(0.01, 12, 1000, 0, 0, bad, 0, 0, 0);
    }, /std_dev/);
  }
});
await test("Given a range edge within 2 standard deviations, when run, then the note names the input", (): void => {
  const warn = console.warn;
  console.warn = (): void => undefined;
  try {
    const row = uncertain.fv_u(-0.99, 12, -100, 0, 0, 0.01, 0, 0, 0)[0] as (number | string)[];
    assert.match(String(row[2]), /near_limit: rate/);
    assert.ok(Number.isFinite(row[0] as number));
  } finally {
    console.warn = warn;
  }
});
await test("Given a nominal value outside its range, when run, then the call fails as the plain call does", (): void => {
  assert.throws((): void => {
    plain.fv(-2, 12, -100, 0, 0);
  });
  assert.throws((): void => {
    uncertain.fv_u(-2, 12, -100, 0, 0, 0.01, 0, 0, 0);
  });
});
