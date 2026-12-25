// Replays tests/data/simplex_cases.tsv through the wasm module (objective and status), and one invalid input.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as wrapper from "../js/finite-math.js";

const m = await wrapper.load(await readFile(process.argv[2]));
const fraction = (t) => { const [p, q = "1"] = t.split("/"); return Number(p) / Number(q); };
const list = (t) => t.split(" ").filter(Boolean);
const lines = (await readFile(new URL("../../tests/data/simplex_cases.tsv", import.meta.url), "utf8"))
  .split("\n").filter((l) => l && !l.startsWith("#"));
let count = 0;

for (const line of lines) {
  const f = line.split("\t");
  // A float holds only binary fractions: a case with another denominator is for the exact C and Go forms.
  const dyadic = [4, 5, 7].every((k) => list(f[k]).every((t) => { const q = Number(t.split("/")[1] ?? 1); return (q & (q - 1)) === 0; }));
  if (!dyadic) continue;
  const c = list(f[4]).map(fraction), a = list(f[5]).map(fraction), b = list(f[7]).map(fraction);
  const r = m.f64.lpSolve(f[1], c, a, list(f[6]), b);
  count++;
  if (f[0] === "opt") {
    assert.equal(r.status, "optimal", line);
    // Rust test tolerance is exact; the double of the exact objective is the nearest float.
    assert.equal(r.objective, fraction(f[8]), line);
    let by = 0;
    b.forEach((bi, i) => { by += bi * r.dual[i]; });
    assert(Math.abs(by - r.objective) <= 1e-9 * Math.max(1, Math.abs(by)), `duality ${line}`);
  } else {
    assert.equal(r.status, f[0] === "infeasible" ? "infeasible" : "unbounded", line);
  }
}
assert(count >= 100, `cases: ${count}`);
const t = m.f64.lpSolve("max", [3, 5], [1, 0, 0, 2, 3, 2], ["<=", "<=", "<="], [4, 12, 18]);
assert.deepEqual([t.objective, ...t.x, ...t.dual], [36, 2, 6, 0, 1.5, 1]);
assert.throws(() => m.f64.lpSolve("max", [], [], ["<="], [1]), wrapper.FiniteMathError);
assert.throws(() => m.f64.lpSolve("max", [1], [1], ["<"], [1]), /bad_call/);
assert.throws(() => m.f64.lpSolve("max", [Infinity], [1], ["<="], [1]), wrapper.FiniteMathError);
console.log(`lp: ${count} reference cases, textbook case and invalid inputs ok`);
