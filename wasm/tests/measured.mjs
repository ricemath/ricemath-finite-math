// Measured inputs through the WebAssembly module: node wasm/tests/measured.mjs <module.wasm> <tests/data/uncertain_reference.tsv>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { FiniteMathError, load } from "../js/finite-math.js";

const m = await load(readFileSync(process.argv[2]));
const rows = readFileSync(process.argv[3], "utf8").split("\n").filter((l) => l && !l.startsWith("#"));
const member = {
  simple_interest: "simpleInterest", compound_amount: "compoundAmount", continuous_amount: "continuousAmount",
  effective_rate: "effectiveRate", nominal_rate: "nominalRate", time_to_multiple: "timeToMultiple",
  sum_of_years_digits: "sumOfYearsDigits",
};
const close = (a, b, what) => {
  const tol = Math.max(1e-9 * Math.abs(b), 1e-12);
  assert.ok(Math.abs(a - b) <= tol, `${what}: ${a} vs ${b}`);
};
/** Plain argument list with the given real inputs at their positions, plus the timing argument. */
function build(fn, extra, reals) {
  const e = Object.fromEntries(extra.split(",").filter(Boolean).map((p) => p.split("=")).map(([k, v]) => [k, Number(v)]));
  const w = e.when === 1 ? "begin" : "end";
  switch (fn) {
    case "ipmt": case "ppmt": return [[reals[0], e.per, reals[1], reals[2], reals[3]], w];
    case "compound_amount": return [[reals[0], reals[1], e.m, reals[2]]];
    case "effective_rate": case "nominal_rate": return [[reals[0], e.m]];
    case "sum_of_years_digits": return [[reals[0], reals[1], e.life, e.period]];
    case "fv": case "pv": case "pmt": case "nper": case "rate": return [reals, w];
    default: return [reals];
  }
}
let checked = 0;
console.warn = () => {};
for (const row of rows) {
  const [fn, extra, v, s, g, sd] = row.split("\t");
  const values = v.split(",").map(Number), devs = s.split(",").map(Number), grad = g.split(",").map(Number);
  const name = member[fn] ?? fn.replace(/_(\w)/g, (_, c) => c.toUpperCase());
  const f = m.f64[name];
  assert.ok(f, `member ${name}`);
  const [args, ...rest] = build(fn, extra, values.map((x, i) => ({ value: x, stdDev: devs[i] })));
  let r; try { r = f(...args, ...rest); } catch (e) { throw new Error(`${row}: ${e.message}`); }
  const [plainArgs, ...plainRest] = build(fn, extra, values);
  assert.equal(Object.is(r.value, f(...plainArgs, ...plainRest)), true, `${fn}: nominal bits`);
  close(r.stdDev, Number(sd), `${fn} stdDev`);
  assert.equal(r.gradient.length, grad.length);
  grad.forEach((x, i) => close(r.gradient[i], x, `${fn} gradient ${i}`));
  // Mixed: first real input plain (exact), the others measured.
  if (values.length > 1) {
  const mixed = build(fn, extra, values.map((x, i) => (i === 0 ? x : { value: x, stdDev: devs[i] })));
  const rm = f(...mixed[0], ...mixed.slice(1));
  assert.equal(Object.is(rm.value, r.value), true, `mixed ${fn} ${extra} ${JSON.stringify(rm)} ${JSON.stringify(r)}`);
  assert.ok(rm.stdDev <= r.stdDev * (1 + 1e-12) + 1e-300);
  }
  checked++;
}
assert.ok(checked >= 40, `rows ${checked}`);

// All exact records give zero deviation; a zero deviation adds no variance.
const exact = m.f64.pmt({ value: 0.01, stdDev: 0 }, { value: 12, stdDev: 0 }, 1000, 0);
assert.equal(exact.stdDev, 0);
assert.equal(exact.value, m.f64.pmt(0.01, 12, 1000, 0));

// Correlated use of the gradient: variance = sum g_i g_j u_i u_j r_ij; independent equals the diagonal.
const x = m.f64.simpleInterest({ value: 1000, stdDev: 10 }, { value: 0.05, stdDev: 0.01 }, { value: 2, stdDev: 0.1 });
const u = [10, 0.01, 0.1];
const corr = [[1, 0.5, 0], [0.5, 1, 0], [0, 0, 1]];
let diag = 0, full = 0;
for (let i = 0; i < 3; i++) {
  diag += (x.gradient[i] * u[i]) ** 2;
  for (let j = 0; j < 3; j++) full += x.gradient[i] * x.gradient[j] * u[i] * u[j] * corr[i][j];
}
close(x.stdDev, Math.sqrt(diag), "independent identity");
assert.ok(full > diag);

// Errors.
assert.throws(() => m.f64.fv({ value: 0.01, stdDev: -1 }, 12, -100, -100),
  (e) => e instanceof FiniteMathError && e.input === "rate" && /std_dev/.test(e.reason));
assert.throws(() => m.f64.fv({ value: 0.01, stdDev: NaN }, 12, -100, -100), /std_dev/);
assert.throws(() => m.f64.fv({ value: -1, stdDev: 0.1 }, 12, -100, -100), (e) => e instanceof FiniteMathError);
class Uncertain { constructor() { this.value = 1; this.stdDev = 0.1; this.correlations = []; } }
assert.throws(() => m.f64.fv(new Uncertain(), 12, -100, -100), /correlations/);

// Near limit: named in near_limit and warnings, and printed by console.warn.
const seen = [];
const warn = () => {};
console.warn = (t) => seen.push(t);
const near = m.f64.fv({ value: 0.01, stdDev: 0.6 }, 12, -100, -100);
console.warn = warn;
assert.equal(near.near_limit, "rate");
assert.deepEqual(near.warnings, ["near_limit: rate"]);
assert.deepEqual(seen, ["near_limit: rate"]);
assert.ok(Number.isFinite(near.stdDev));

// The plain path keeps its type and error.
assert.equal(typeof m.f64.fv(0.01, 12, -100, -100), "number");
assert.throws(() => m.f64.fv(-1, 12, -100, -100), (e) => e instanceof FiniteMathError && e.input === "rate");
console.log(`measured: ${checked} reference rows ok`);
