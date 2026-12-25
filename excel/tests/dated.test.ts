import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import {
  irr_at_times,
  irr_on_dates,
  irr_on_dates_all,
  irr_on_dates_u,
  npv_at_times,
  npv_on_dates,
  npv_on_dates_u,
  npv_on_dates_year,
} from "../src/dated.ts";

const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));

// The reference file of tests/, read in place.
const file = fileURLToPath(new URL("../../tests/fixtures/dated.tsv", import.meta.url));
const rows = readFileSync(file, "utf8")
  .split("\n")
  .filter((l): boolean => l !== "" && !l.startsWith("#") && !l.startsWith("kind"))
  .map((l): [string, number[]] => {
    const [kind = "", ...rest] = l.split("\t");
    return [kind, rest.map(Number)];
  });
const col = (v: number[]): number[][] => v.map((x): number[] => [x]);
const eps = Number.EPSILON;

await test("Given the xnpv rows, when the cell functions run, then they match the reference", (): void => {
  let n = 0;
  for (const [kind, v] of rows) {
    if (kind !== "xnpv") continue;
    const k = v[1] ?? 0;
    const p = col(v.slice(2, 2 + k));
    const d = col(v.slice(2 + k, 2 + 2 * k));
    const o = v.slice(2 + 2 * k);
    const rate = v[0] ?? 0;
    const y = npv_on_dates(rate, p, d);
    assert.ok(Math.abs(y - (o[0] ?? 0)) <= 64 * eps * (o[1] ?? 0), `xnpv ${String(y)}`);
    assert.equal(npv_on_dates_year(rate, p, d, 365), y);
    const years = col(v.slice(2 + k, 2 + 2 * k).map((x): number => (x - (v[2 + k] ?? 0)) / 365));
    const z = npv_at_times(rate, p, years);
    assert.ok(Math.abs(z - (o[0] ?? 0)) <= 64 * eps * (o[1] ?? 0), "npv_at_times");
    const u = npv_on_dates_u(rate, 0, p, col(new Array<number>(k).fill(0)), d);
    assert.deepEqual(u, [[y, 0]]);
    n += 1;
  }
  assert.ok(n >= 20, `${String(n)} rows`);
});

await test("Given the xirr rows, when the cell functions run, then they match the reference", (): void => {
  let n = 0;
  for (const [kind, v] of rows) {
    if (kind !== "xirr") continue;
    const k = v[0] ?? 0;
    const p = col(v.slice(1, 1 + k));
    const d = col(v.slice(1 + k, 1 + 2 * k));
    const o = v.slice(1 + 2 * k);
    const x = 1 + (o[0] ?? 0);
    const allowed = Math.max(((eps * (o[1] ?? 0)) / Math.abs(o[2] ?? 1)) * x, eps * x);
    const r = irr_on_dates(p, d, 0.1);
    assert.ok(Math.abs(r - (o[0] ?? 0)) <= 64 * allowed, `xirr ${String(r)}`);
    const first = v[1 + k] ?? 0;
    const years = col(v.slice(1 + k, 1 + 2 * k).map((t): number => (t - first) / 365));
    assert.ok(Math.abs(irr_at_times(p, years) - (o[0] ?? 0)) <= 64 * allowed, "irr_at_times");
    const u = irr_on_dates_u(p, col(new Array<number>(k).fill(0.5)), d, 0.1);
    assert.equal(u[0]?.[0], r);
    n += 1;
  }
  assert.ok(n >= 18, `${String(n)} rows`);
});

await test("Given a two-root row, when the all-rates function runs, then it lists the roots", (): void => {
  for (const [kind, v] of rows) {
    if (kind !== "roots") continue;
    const roots = irr_on_dates_all(col(v.slice(1, 4)), col(v.slice(4, 7)), v[7] ?? 0, v[8] ?? 0, 4);
    assert.equal(roots[0]?.length, v[9]);
    roots[0]?.forEach((r, i): void => {
      assert.ok(Math.abs(r - (v[10 + i] ?? 0)) <= 1e-13);
    });
  }
});

await test("Given an invalid input, when a cell function runs, then the cell shows an error", (): void => {
  const p = col([-100, 110]);
  assert.throws((): number => npv_on_dates(0.1, p, col([10, 5])), /day_numbers/);
  assert.throws((): number => npv_on_dates(-1, p, col([0, 365])), /rate/);
  assert.throws((): number => irr_on_dates(col([100, 110]), col([0, 365]), 0.1), /amounts/);
});

await test("Given docs/excel.md, when its dated example runs, then the output equals the page", (): void => {
  const page = readFileSync(fileURLToPath(new URL("../../docs/excel.md", import.meta.url)), "utf8");
  const block = /<!-- expected output of the dated example -->\s*```text\n([\s\S]*?)```/.exec(page);
  assert.ok(block, "docs/excel.md: missing expected output of the dated example");
  const p = "{-10000;2750;4250;3250;2750}";
  const d = "{0;60;303;411;456}";
  const amounts = col([-10000, 2750, 4250, 3250, 2750]);
  const dates = col([0, 60, 303, 411, 456]);
  const shown =
    `=FINITEMATH.NPV_ON_DATES(0.09,${p},${d})\t${npv_on_dates(0.09, amounts, dates).toPrecision(12)}\n` +
    `=FINITEMATH.IRR_ON_DATES(${p},${d},0.1)\t${irr_on_dates(amounts, dates, 0.1).toPrecision(12)}\n`;
  assert.equal(block[1], shown);
});
