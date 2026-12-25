import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import {
  bond_duration,
  bond_price,
  bond_yield,
  day_count_factor,
  day_count_factor_icma,
  days_between,
  is_leap_year,
  zero_coupon_price,
  zero_coupon_yield,
} from "../src/functions.ts";

const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
const wasm = await load(readFileSync(path));
setEngine(wasm);
const EPS = 2 ** -52;

function table(file: string, kind: string): number[][] {
  return readFileSync(new URL(`../../tests/fixtures/${file}`, import.meta.url), "utf8")
    .split("\n")
    .filter((line): boolean => line.startsWith(`${kind}\t`))
    .map((line): number[] => line.split("\t").slice(1).map(Number));
}
function close(y: number | undefined, o: number | undefined, eps: number): boolean {
  assert.ok(y !== undefined && o !== undefined);
  return Math.abs(y - o) / Math.max(Math.abs(o), 1e-300) <= eps * EPS;
}
function bound(r: number[]): [number, number, number, number, number, number] {
  const [a, b, c, d, e, f] = r;
  assert.ok(a !== undefined && b !== undefined && c !== undefined);
  assert.ok(d !== undefined && e !== undefined && f !== undefined);
  return [a, b, c, d, e, f];
}

await test("Given the bond reference rows, when priced, then every part is inside the Rust bound", (): void => {
  const rows = table("bonds.tsv", "price");
  assert.ok(rows.length > 150);
  for (const r of rows) {
    const args = bound(r);
    const price = bond_price(...args, r[6] ?? NaN)[0];
    const dur = bond_duration(...args, r[6] ?? NaN)[0];
    assert.ok(price !== undefined && dur !== undefined);
    for (const [i, w] of [r[7], r[8], r[9]].entries()) assert.ok(close(price[i], w, 16), String(r));
    for (const [i, w] of [r[10], r[11], r[12], r[13]].entries())
      assert.ok(close(dur[i], w, 256), String(r));
  }
});

await test("Given the yield and zero reference rows, when solved, then the yield is inside the bound", (): void => {
  for (const r of table("bonds.tsv", "yield")) {
    const y = bond_yield(r[6] ?? NaN, ...bound(r));
    const slack =
      Math.abs(r[7] ?? NaN) + 1 / (bond_duration(...bound(r), r[7] ?? NaN)[0]?.[1] ?? NaN);
    assert.ok(Math.abs(y - (r[7] ?? NaN)) <= 16 * EPS * slack, String(r));
  }
  for (const r of table("bonds.tsv", "zero")) {
    const [face, f, years, y, price, want] = r;
    assert.ok(face && f && years !== undefined && y !== undefined && price && want !== undefined);
    assert.ok(close(zero_coupon_price(face, y, f, years), price, 16), String(r));
    const got = zero_coupon_yield(price, face, f, years);
    assert.ok(Math.abs(got - want) <= 16 * EPS * (Math.abs(want) + 1 / years), String(r));
  }
});

function dayLines(kind: string): string[] {
  return readFileSync(new URL("../../tests/fixtures/daycount.tsv", import.meta.url), "utf8")
    .split("\n")
    .filter((l): boolean => l.startsWith(`${kind}\t`));
}

await test("Given the day count pair rows, when replayed, then days and ISDA fractions agree", (): void => {
  let pairs = 0;
  for (const line of dayLines("pair")) {
    const c = line.split("\t");
    const d = c.slice(1, 7).map(Number) as [number, number, number, number, number, number];
    assert.equal(days_between(...d), Number(c[7]));
    const row = day_count_factor(...d, 5)[0];
    const [n, m] = (c[13] ?? "").split("/").map(Number);
    assert.ok(row !== undefined && n !== undefined);
    assert.equal((row[0] ?? NaN) * (m ?? 1), n * (row[1] ?? NaN));
    pairs += 1;
  }
  assert.ok(pairs >= 2000);
  assert.equal(is_leap_year(2000), true);
  assert.equal(is_leap_year(1900), false);
});

await test("Given the ICMA rows, when replayed, then the fractions agree", (): void => {
  for (const line of dayLines("icma")) {
    const c = line
      .split("\t")
      .slice(1)
      .map((x): number => Number(x.split("/")[0]));
    const row = day_count_factor_icma(
      c[0] ?? 0,
      c[1] ?? 0,
      c[2] ?? 0,
      c[3] ?? 0,
      c[4] ?? 0,
      c[5] ?? 0,
      c[6] ?? 0,
      c[7] ?? 0,
      c[8] ?? 0,
      c[9] ?? 0,
    )[0];
    const [n, m] = (line.split("\t")[11] ?? "").split("/").map(Number);
    assert.ok(row !== undefined && n !== undefined);
    assert.equal((row[0] ?? NaN) * (m ?? 1), n * (row[1] ?? NaN));
  }
});

await test("Given an invalid input, when a bond or date function runs, then the cell error is NUM", (): void => {
  for (const run of [
    (): unknown => bond_price(-1, 0.05, 2, 10, 100, 1, 0.04),
    (): unknown => bond_yield(-5, 100, 0.05, 2, 10, 100, 1),
    (): unknown => bond_duration(100, 0.05, 0, 10, 100, 1, 0.04),
    (): unknown => zero_coupon_price(100, 0.04, 2.5, 5),
    (): unknown => zero_coupon_yield(-1, 100, 2, 5),
    (): unknown => days_between(2021, 2, 30, 2021, 3, 1),
    (): unknown => day_count_factor(2020, 1, 1, 2021, 1, 1, 9),
    (): unknown => day_count_factor_icma(2020, 1, 1, 2021, 1, 1, 2020, 7, 1, 0),
  ])
    assert.throws(run, { code: "#NUM!" });
});
