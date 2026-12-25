import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import { lp_solve, lp_solve_exact } from "../src/functions.ts";

const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));

await test("Given the textbook problem, when LP_SOLVE runs, then x, objective and duals come with fraction text", (): void => {
  const out = lp_solve(
    "max",
    [[3, 5]],
    [
      [1, 0],
      [0, 2],
      [3, 2],
    ],
    [["<=", "<=", "<="]],
    [[4], [12], [18]],
  );
  assert.deepEqual(out[0], ["status", "optimal", 3]);
  assert.deepEqual(out[1], ["objective", 36, "36"]);
  assert.deepEqual(out[2], ["x1", 2, "2"]);
  assert.deepEqual(out[3], ["x2", 6, "6"]);
  assert.deepEqual(out[5], ["dual2", 1.5, "3/2"]);
});

await test("Given an infeasible problem, when LP_SOLVE runs, then only the status row returns", (): void => {
  const out = lp_solve("max", [[1]], [[1], [1]], [["<=", ">="]], [[1], [2]]);
  assert.equal(out.length, 1);
  assert.equal(out[0]?.[1], "infeasible");
});

await test("Given a bad sense or relation, when LP_SOLVE runs, then an error is thrown", (): void => {
  assert.throws(() => lp_solve("big", [[1]], [[1]], [["<="]], [[1]]), { code: "#NUM!" });
  assert.throws(() => lp_solve("max", [[1]], [[1]], [["<"]], [[1]]), { code: "#VALUE!" });
});

await test("Given the textbook problem, when LP_SOLVE_EXACT runs, then values come as numerator and denominator", (): void => {
  const out = lp_solve_exact(
    "max",
    [[3, 5]],
    [
      [1, 0],
      [0, 2],
      [3, 2],
    ],
    [["<=", "<=", "<="]],
    [[4], [12], [18]],
  );
  assert.deepEqual(out[0], ["status", "optimal", 3]);
  assert.deepEqual(out[1], ["objective", 36, 1]);
  assert.deepEqual(out[3], ["x2", 6, 1]);
  assert.deepEqual(out[5], ["dual2", 3, 2]);
});

await test("Given fraction text, when LP_SOLVE_EXACT runs, then the optimum is exact", (): void => {
  const out = lp_solve_exact("max", [[1]], [[2]], [["<="]], [["1/3"]]);
  assert.deepEqual(out[2], ["x1", 1, 6]);
});

await test("Given a bad sense, relation or fraction, when LP_SOLVE_EXACT runs, then an error is thrown", (): void => {
  assert.throws(() => lp_solve_exact("big", [[1]], [[1]], [["<="]], [[1]]), { code: "#NUM!" });
  assert.throws(() => lp_solve_exact("max", [[1]], [[1]], [["<"]], [[1]]), { code: "#VALUE!" });
  assert.throws(() => lp_solve_exact("max", [[0.5]], [[1]], [["<="]], [[1]]), { code: "#VALUE!" });
});
