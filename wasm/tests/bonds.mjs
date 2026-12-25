// Bonds and day counts through the WebAssembly module, replayed against the reference files of tests/fixtures.
// Run: node wasm/tests/bonds.mjs <module.wasm> <tests/fixtures/bonds.tsv> <tests/fixtures/daycount.tsv>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { FiniteMathError, load } from "../js/finite-math.js";

const m = await load(readFileSync(process.argv[2]));
const table = (path, kind) => readFileSync(path, "utf8").split("\n")
  .filter((l) => l.startsWith(`${kind}\t`)).map((l) => l.split("\t").slice(1));
const EPS = 2 ** -52;
const rel = (y, o) => Math.abs(y - o) / Math.max(Math.abs(o), 1e-300) / EPS;
const bondOf = (r) => ({ face: +r[0], couponRate: +r[1], frequency: +r[2], periods: +r[3], redemption: +r[4], nextCouponFraction: +r[5] });
const f = m.f64;
const cases = [];
const test = (name, run) => cases.push([name, run]);

test("price and duration replay", () => {
  let wp = 0, wd = 0;
  const rows = table(process.argv[3], "price");
  assert(rows.length > 150);
  for (const r of rows) {
    const p = f.bondPrice(bondOf(r), +r[6]);
    wp = Math.max(wp, rel(p.dirty, +r[7]), rel(p.accrued, +r[8]), rel(p.clean, +r[9]));
    const d = f.bondDuration(bondOf(r), +r[6]);
    wd = Math.max(wd, rel(d.macaulay, +r[10]), rel(d.modified, +r[11]), rel(d.convexity, +r[12]), rel(d.priceChange1bp, +r[13]));
  }
  assert(wp <= 16, `price ${wp} eps`);
  assert(wd <= 256, `duration ${wd} eps`);
});
test("yield replay", () => {
  let worst = 0;
  for (const r of table(process.argv[3], "yield")) {
    const b = bondOf(r);
    const y = f.bondYield(+r[6], b);
    const scale = Math.abs(+r[7]) + 1 / f.bondDuration(b, +r[7]).modified;
    worst = Math.max(worst, Math.abs(y - +r[7]) / (EPS * scale));
  }
  assert(worst <= 16, `yield ${worst}`);
});
test("zero coupon replay", () => {
  let worst = 0;
  const rows = table(process.argv[3], "zero");
  assert(rows.length > 20);
  for (const r of rows) {
    worst = Math.max(worst, rel(f.zeroCouponPrice(+r[0], +r[3], +r[1], +r[2]), +r[4]));
  }
  assert(worst <= 16, `zero price ${worst}`);
});
test("day counts replay", () => {
  const frac = (s) => { const [a, b] = s.split("/"); return [BigInt(a), BigInt(b ?? 1)]; };
  const names = ["30/360", "30E/360", "Actual/360", "Actual/365", "Actual/364", "Actual/Actual ISDA"];
  const pairs = table(process.argv[4], "pair");
  assert.equal(pairs.length, 2000);
  for (const r of pairs) {
    const a = r.slice(0, 3).map(Number), b = r.slice(3, 6).map(Number);
    assert.equal(f.daysBetween(a, b), +r[6]);
    names.forEach((name, k) => {
      const got = f.dayCountFactor(a, b, name);
      const [n, d] = frac(r[7 + k]);
      assert.equal(BigInt(got.numerator) * d, n * BigInt(got.denominator), `${r} ${name}`);
      assert(Math.abs(got.factor - Number(n) / Number(d)) <= 4 * EPS * Math.max(1, Math.abs(got.factor)));
    });
  }
  const icma = table(process.argv[4], "icma");
  assert.equal(icma.length, 300);
  for (const r of icma) {
    const got = f.dayCountFactor(r.slice(0, 3).map(Number), r.slice(3, 6).map(Number), "Actual/Actual ICMA",
      { nextCoupon: r.slice(6, 9).map(Number), frequency: +r[9] });
    const [n, d] = frac(r[10]);
    assert.equal(BigInt(got.numerator) * d, n * BigInt(got.denominator), `${r}`);
  }
  assert(f.isLeapYear(2000) && f.isLeapYear(2024) && !f.isLeapYear(1900));
});
test("invalid input is an error, not a crash", () => {
  assert.throws(() => f.bondPrice({ ...bondOf(["100", "0.05", "0", "1", "100", "1"]) }, 0.05), FiniteMathError);
  assert.throws(() => f.daysBetween([2023, 2, 30], [2023, 3, 1]), FiniteMathError);
  assert.throws(() => f.dayCountFactor([2023, 1, 1], [2023, 2, 1], "nope"), FiniteMathError);
});

for (const [name, run] of cases) { run(); console.log(`ok ${name}`); }
