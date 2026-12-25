// Dated cash flows through the WebAssembly module, replayed from tests/fixtures/dated.tsv (read in place):
// node wasm/tests/dated.mjs <module.wasm> <tests/fixtures/dated.tsv>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { FiniteMathError, load } from "../js/finite-math.js";

const m = await load(readFileSync(process.argv[2]));
const rows = readFileSync(process.argv[3], "utf8").split("\n").filter((l) => l && !l.startsWith("#") && !l.startsWith("kind"))
  .map((l) => l.split("\t"));
const eps = Number.EPSILON;
const counts = { xnpv: 0, xirr: 0, roots: 0, err: 0 };
for (const [kind, ...f] of rows) {
  const v = f.map(Number);
  counts[kind]++;
  if (kind === "xnpv") {
    const k = v[1], p = v.slice(2, 2 + k), d = v.slice(2 + k, 2 + 2 * k), o = v.slice(2 + 2 * k);
    const y = m.f64.xnpv(v[0], p, d);
    assert.ok(Math.abs(y - o[0]) <= 64 * eps * o[1], `xnpv ${y} ${o[0]}`);
    const years = d.map((x) => (x - d[0]) / 365);
    assert.ok(Math.abs(m.f64.npvDated(v[0], p, years) - o[0]) <= 64 * eps * o[1], "npvDated");
    assert.equal(m.f64.xnpvWith(v[0], p, d, 365), y);
    const u = m.f64.xnpvU(v[0], 0, p, p.map(() => 0), d);
    assert.equal(u.value, y);
    assert.equal(u.stdDev, 0);
    const y32 = m.f32.xnpv(v[0], p, d);
    assert.ok(Math.abs(y32 - o[0]) <= 1e-3 * o[1], `xnpv f32 ${y32}`);
  } else if (kind === "xirr") {
    const k = v[0], p = v.slice(1, 1 + k), d = v.slice(1 + k, 1 + 2 * k), o = v.slice(1 + 2 * k);
    const r = m.f64.xirr(p, d, 0.1);
    const x = 1 + o[0];
    const allowed = Math.max(eps * o[1] / Math.abs(o[2]) * x, eps * x);
    assert.ok(Math.abs(r - o[0]) <= 64 * allowed, `xirr ${r} ${o[0]}`);
    const years = d.map((t) => (t - d[0]) / 365);
    assert.ok(Math.abs(m.f64.irrDated(p, years) - o[0]) <= 64 * allowed, "irrDated");
    assert.equal(m.f64.xirrU(p, p.map(() => 0.5), d, 0.1).value, r);
  } else if (kind === "roots") {
    const p = v.slice(1, 4), d = v.slice(4, 7);
    const r = m.f64.xirrAll(p, d, v[7], v[8], 4);
    assert.equal(r.length, v[9]);
    r.forEach((x, i) => assert.ok(Math.abs(x - v[10 + i]) <= 1e-13, `root ${x}`));
    assert.throws(() => m.f64.xirrAll(p, d, -0.5, 5, 1), (e) => e instanceof FiniteMathError && e.input === "out");
  } else {
    assert.throws(() => m.f64.xirr(v.slice(1, 4), v.slice(4, 7), 0.1), (e) => e instanceof FiniteMathError && e.code === "no_solution");
  }
}
assert.ok(counts.xnpv >= 20 && counts.xirr >= 18 && counts.roots >= 1 && counts.err >= 1, JSON.stringify(counts));
// The check values of the Microsoft support pages; dates as Date objects.
const p = [-10000, 2750, 4250, 3250, 2750];
const dates = ["2008-01-01", "2008-03-01", "2008-10-30", "2009-02-15", "2009-04-01"].map((s) => new Date(`${s}T15:30:00Z`));
assert.ok(Math.abs(m.f64.xnpv(0.09, p, dates) - 2086.65) < 0.005);
assert.ok(Math.abs(m.f64.xirr(p, dates) - 0.373362535) < 5e-9);
// One invalid input: a day before the first day. The error does not cross the call as a trap.
assert.throws(() => m.f64.xnpv(0.1, [-100, 110], [10, 5]), (e) => e instanceof FiniteMathError && e.input === "day_numbers");
assert.throws(() => m.f64.xnpv(0.1, [-100, 110], [0, 0.5]), (e) => e instanceof FiniteMathError && e.status === 100);
// The example of docs/wasm.md: the page block must equal the output.
const page = readFileSync(new URL("../../docs/wasm.md", import.meta.url), "utf8");
const block = /<!-- expected output of the dated example -->\s*```text\n([\s\S]*?)```/.exec(page);
assert.ok(block, "docs/wasm.md: missing expected output of the dated example");
const d0 = [0, 60, 303, 411, 456];
const shown = `dated xnpv ${m.f64.xnpv(0.09, p, d0).toFixed(6)}\ndated xirr ${m.f64.xirr(p, d0, 0.1).toFixed(6)}\n`;
assert.equal(block[1], shown);
console.log("dated.mjs: OK");
