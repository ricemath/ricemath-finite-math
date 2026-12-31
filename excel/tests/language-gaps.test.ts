import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fields } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path);
const wasm = await load(readFileSync(path));
setEngine(wasm);
type Cell = number | string;
type Input = number | string | Cell[][];
const bound = functions as unknown as Record<string, (...args: Input[]) => Cell[][]>;

await test("Given financial inputs, when the helpers run, then every record field spills with identical bits", (): void => {
  const a = { principal: 1000, ratePercentPerYear: 6, paymentsPerYear: 12, payments: 12, fees: 0 };
  const b = { ...a, ratePercentPerYear: 5, fees: 10 };
  const cases: [string, Input[], object][] = [
    [
      "loan_summary",
      [1000, 6, 12, 12, 2027, 1, 31],
      wasm.f64.loanSummary({ ...a, firstPayment: [2027, 1, 31] }),
    ],
    [
      "loan_compare",
      [[[1000, 6, 12, 12, 0]], [[1000], [5], [12], [12], [10]]],
      wasm.f64.loanCompare({ a, b }),
    ],
    [
      "extra_payment_effect",
      [1000, 6, 12, 12, 10],
      wasm.f64.extraPaymentEffect({ ...a, extraPayment: 10 }),
    ],
    [
      "extra_payment_effect",
      [1000, 0, 12, 12, 0],
      wasm.f64.extraPaymentEffect({ ...a, ratePercentPerYear: 0, extraPayment: 0 }),
    ],
    [
      "savings_goal",
      [2000, 100, 3, 12, 12, 0],
      wasm.f64.savingsGoal({
        target: 2000,
        startBalance: 100,
        ratePercentPerYear: 3,
        depositsPerYear: 12,
        deposits: 12,
        when: 0,
      }),
    ],
    [
      "savings_goal",
      [100, 200, 0, 12, 12, 1],
      wasm.f64.savingsGoal({
        target: 100,
        startBalance: 200,
        ratePercentPerYear: 0,
        depositsPerYear: 12,
        deposits: 12,
        when: 1,
      }),
    ],
  ];
  for (const [name, args, expected] of cases) {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.deepEqual(
      fn(...args),
      Object.entries(expected)
        .map(([key, value]: [string, unknown]): Cell[] => [
          key,
          ...(Array.isArray(value)
            ? (value as number[])
            : [typeof value === "boolean" ? Number(value) : (value as Cell)]),
        ])
        .map((row, _, rows): Cell[] => [
          ...row,
          ...Array<Cell>(Math.max(...rows.map((r): number => r.length)) - row.length).fill(""),
        ]),
    );
  }
});

await test("Given generated simplex data, when LP_SOLVE_STEPS runs, then status and every tableau match wasm", (): void => {
  const fn = bound.lp_solve_steps;
  assert.ok(fn);
  const rows = fields(new URL("../../tests/data/simplex_cases.tsv", import.meta.url));
  for (const row of rows) {
    const [status, sense, , , c, a, relations, b] = row;
    assert.ok(c && a && b && relations && (sense === "max" || sense === "min"));
    const coefficients = c.split(" ");
    const constraints = a.split(" ");
    const rel = relations.split(" ") as ("<=" | ">=" | "=")[];
    const rhs = b.split(" ");
    const expected: Cell[][] = [];
    let step = 0;
    const result = wasm.f64.lpSolveSteps(
      sense,
      coefficients,
      constraints,
      rel,
      rhs,
      (tableau): void => {
        step++;
        tableau.cells.forEach((cells, i): void => {
          cells.forEach((value, j): void => {
            expected.push([
              step,
              tableau.phase,
              tableau.entering ?? "",
              tableau.leaving ?? "",
              i,
              j,
              value.num,
              value.den,
            ]);
          });
        });
      },
    );
    assert.equal(result.status, status === "opt" ? "optimal" : status);
    assert.deepEqual(fn(sense, [coefficients], [constraints], [rel], [rhs]), [
      [
        "status",
        result.status,
        "pivots",
        result.pivots,
        "alternativeOptima",
        Number(result.alternativeOptima),
        "",
        "",
      ],
      ...expected,
    ]);
  }
});

await test("Given invalid helper inputs, when dispatched, then Excel reports the error", (): void => {
  const cases: [string, Input[]][] = [
    ["loan_summary", [1000, 6, 12.5, 12, 2027, 1, 1]],
    ["loan_summary", [1000, 6, 12, 12, 2027, 2, 30]],
    ["loan_compare", [[[1000, 6, 12, 12]], [[1000, 6, 12, 12, 0]]]],
    ["loan_compare", [[[1000, 6, 12, 1.5, 0]], [[1000, 6, 12, 12, 0]]]],
    ["extra_payment_effect", [1000, 6, 12, 12, -1]],
    ["extra_payment_effect", [1000, 6, 12, NaN, 1]],
    ["savings_goal", [1000, 0, Infinity, 12, 12, 0]],
    ["savings_goal", [1000, 0, 0, 12, 12, 2]],
    ["lp_solve_steps", ["bad", [[1]], [[1]], [["<="]], [[1]]]],
    ["lp_solve_steps", ["max", [[1]], [[1]], [["<"]], [[1]]]],
  ];
  for (const [name, args] of cases) {
    const fn = bound[name];
    assert.ok(fn);
    assert.throws(
      (): unknown => fn(...args),
      (error: unknown): boolean =>
        error instanceof Error &&
        "code" in error &&
        ["#NUM!", "#VALUE!"].includes(String(error.code)),
      name,
    );
  }
});
