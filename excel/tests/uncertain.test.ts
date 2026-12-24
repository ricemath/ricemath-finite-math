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
type Row = (number | string)[];
type Fn = (...args: number[]) => Row[];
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
  const e: Record<string, number | undefined> = {};
  for (const part of extra.split(",").filter(Boolean)) {
    const [key = "", value = ""] = part.split("=");
    e[key] = Number(value);
  }
  const [a = 0, b = 0, c = 0, d = 0] = reals;
  const when = e.when ?? 0;
  const per = e.per ?? 0;
  const m = e.m ?? 0;
  const layouts: Record<string, number[]> = {
    ipmt: [a, per, b, c, d, when],
    ppmt: [a, per, b, c, d, when],
    compound_amount: [a, b, m, c],
    effective_rate: [a, m],
    nominal_rate: [a, m],
    sum_of_years_digits: [a, b, e.life ?? 0, e.period ?? 0],
    fv: [...reals, when],
    pv: [...reals, when],
    pmt: [...reals, when],
    nper: [...reals, when],
    rate: [...reals, when],
  };
  return layouts[fn] ?? reals;
}
function silent<T>(run: () => T): T {
  const warn = console.warn;
  console.warn = (): void => undefined;
  try {
    return run();
  } finally {
    console.warn = warn;
  }
}
await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  const rows = fields(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url));
  let checked = 0;
  for (const [fn = "", extra = "", v = "", s = "", , sd = ""] of rows.slice(1)) {
    const args = plainArgs(fn, extra, v.split(",").map(Number));
    const devs = s.split(",").map(Number);
    const rowsOut = silent((): Row[] =>
      (table[`${fn}_u`] ?? ((): Row[] => []))(...args, ...devs),
    );
    const result = rowsOut[0] ?? [];
    assert.equal(result.length, 3, fn);
    const expected = (plainTable[fn] ?? ((): number => NaN))(...args);
    assert.ok(Object.is(result[0], expected), `${fn}: value has the bits of the plain call`);
    close(Number(result[1]), Number(sd), `${fn} std_dev`);
    checked++;
  }
  assert.ok(checked >= 40, `rows ${String(checked)}`);
});
await test("Given empty or zero deviations, when run, then std_dev is 0 and the note is empty", (): void => {
  const exact = uncertain.pmt_u(0.01, 12, 1000, 0, 0, 0, 0, 0, 0)[0];
  assert.deepEqual(exact, [plain.pmt(0.01, 12, 1000, 0, 0), 0, ""]);
  const loose = uncertain.pmt_u as unknown as (...a: unknown[]) => Row[];
  assert.deepEqual(loose(0.01, 12, 1000, 0, 0, undefined, "", undefined, undefined)[0], exact);
});
await test("Given a bad deviation, when run, then the error names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws((): void => {
      uncertain.pmt_u(0.01, 12, 1000, 0, 0, bad, 0, 0, 0);
    }, /std_dev/);
  }
});
await test("Given a range edge within 2 standard deviations, when run, then the note names the input", (): void => {
  const row = silent((): Row[] => uncertain.fv_u(-0.99, 12, -100, 0, 0, 0.01, 0, 0, 0))[0] ?? [];
  assert.match(String(row[2]), /near_limit: rate/);
  assert.ok(Number.isFinite(Number(row[0])));
});
await test("Given a nominal value outside its range, when run, then the call fails as the plain call does", (): void => {
  assert.throws((): number => plain.fv(-2, 12, -100, 0, 0));
  assert.throws((): Row[] => uncertain.fv_u(-2, 12, -100, 0, 0, 0.01, 0, 0, 0));
});
