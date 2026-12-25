// Exact and step forms of the linear program through the wasm module: the textbook case, the step count, and invalid input.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as wrapper from "../js/finite-math.js";

const m = await wrapper.load(await readFile(process.argv[2]));
const q = ({ num, den }) => num / den;
const r = m.f64.lpSolveExact("max", [3, 5], [1, 0, 0, 2, 3, 2], ["<=", "<=", "<="], [4, 12, 18]);
assert.equal(r.status, "optimal");
assert.deepEqual(r.objective, { num: 36, den: 1 });
assert.deepEqual(r.x.map(q), [2, 6]);
assert.deepEqual(r.dual.map(q), [0, 1.5, 1]);
assert.deepEqual(r.dual[1], { num: 3, den: 2 });
// Fractions as text and pairs: max x subject to 2x <= 1/3 -> x = 1/6.
const f = m.f64.lpSolveExact("max", ["1"], [[2, 1]], ["<="], ["1/3"]);
assert.deepEqual(f.x[0], { num: 1, den: 6 });
assert.deepEqual(f.objective, { num: 1, den: 6 });
assert.equal(m.f64.lpSolveExact("max", [1], [-1], ["<="], [1]).status, "unbounded");
assert.equal(m.f64.lpSolveExact("max", [1], [1, 1], ["<=", ">="], [1, 2]).status, "infeasible");
// Same optimum as the float form.
const fl = m.f64.lpSolve("max", [3, 5], [1, 0, 0, 2, 3, 2], ["<=", "<=", "<="], [4, 12, 18]);
assert.equal(fl.objective, q(r.objective));
// Steps: the Rust doc case gives two tableaux (one pivot and the end).
const seen = [];
const s = m.f64.lpSolveSteps("max", [1], [1], ["<="], [2], (t) => seen.push(t));
assert.equal(s.status, "optimal");
assert.equal(seen.length, 2);
assert.equal(seen[0].entering, 0);
assert.equal(seen[0].leaving, 0);
assert.equal(seen[1].entering, null);
assert.equal(seen[1].cells.length, seen[1].rows + 1);
assert.equal(seen[1].cells[0].length, seen[1].cols + 1);
// Invalid input.
assert.throws(() => m.f64.lpSolveExact("max", [1], [1], ["<"], [1]), /bad_call/);
assert.throws(() => m.f64.lpSolveExact("big", [1], [1], ["<="], [1]), wrapper.FiniteMathError);
assert.throws(() => m.f64.lpSolveExact("max", [0.5], [1], ["<="], [1]), wrapper.FiniteMathError);
assert.throws(() => m.f64.lpSolveExact("max", [[1, 0]], [1], ["<="], [1]), wrapper.FiniteMathError);
assert.throws(() => m.f64.lpSolveExact("max", [], [], ["<="], [1]), wrapper.FiniteMathError);
assert.throws(() => m.f64.lpSolveSteps("max", [1], [1], ["<="], [1], null), wrapper.FiniteMathError);
console.log("lp exact and steps: textbook case, fractions, steps and invalid inputs ok");
