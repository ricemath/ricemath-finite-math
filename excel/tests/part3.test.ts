import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-math.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(path, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
const wasm = await load(readFileSync(path));
setEngine(wasm);
type Arg = number | number[][];
const bound = functions as unknown as Record<string, (...args: Arg[]) => unknown>;
const wrapper = wasm.f64 as unknown as Record<string, (...args: (number | number[])[]) => unknown>;
const square = [
  [3, 1],
  [2, 4],
];
const transition = [
  [0.75, 0.25],
  [0.5, 0.5],
];
const transient = [
  [0.2, 0.3],
  [0.1, 0.4],
];
const cases: [string, Arg[], Arg[]][] = [
  ["determinant", [2, square], [1, [[7]]]],
  ["solve", [2, square, [[4], [6]]], [1, [[7]], [[14]]]],
  ["inverse", [2, square], [1, [[7]]]],
  ["fundamental_matrix", [2, transient], [1, [[0]]]],
  ["expected_steps", [2, transient], [1, [[0.5]]]],
  [
    "absorption_probabilities",
    [
      2,
      2,
      transient,
      [
        [0.2, 0.3],
        [0.3, 0.2],
      ],
    ],
    [1, 1, [[0.5]], [[0.5]]],
  ],
  ["is_row_stochastic", [2, transition, 1e-12], [2, square, 0]],
  ["distribution_after", [2, transition, [[1], [0]], 3], [2, transition, [[0.2, 0.8]], 0]],
  ["stationary_distribution", [2, transition], [1, [[1]]]],
  ["add", [2, 2, square, transition], [1, 3, [[1, 2, 3]], [[4, 5, 6]]]],
  ["multiply", [2, 2, 2, square, transition], [1, 3, 1, [[1, 2, 3]], [[4], [5], [6]]]],
  ["power", [2, square, 3], [2, square, 0]],
  ["nper", [0, -10, 100, 0, 0], [0.01, -20, 100, 0, 1]],
  ["rate", [10, -10, 100, 0, 0], [12, -20, 100, 0, 1]],
  ["fv", [0, 10, -10, 100, 0], [0.01, 12.5, -20, 100, 1]],
  ["pv", [0, 10, -10, 0, 0], [0.01, 12.5, -20, 50, 1]],
  ["pmt", [0, 10, 100, 0, 0], [0.01, 12.5, 100, 50, 1]],
  ["ipmt", [0, 1, 10, 100, 0, 0], [0.01, 2, 12.5, 100, 50, 1]],
  ["ppmt", [0, 1, 10, 100, 0, 0], [0.01, 2, 12.5, 100, 50, 1]],
];
for (const [name, ...inputs] of cases) {
  await test(`Given two valid inputs, when ${name} runs, then wrapper bits and spill shape match`, (): void => {
    const fn = bound[name];
    const member = wrapper[name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase())];
    assert.equal(typeof fn, "function", name);
    assert.ok(fn && member);
    for (const args of inputs) {
      const expected = member(
        ...args.map((arg): number | number[] => (typeof arg === "number" ? arg : arg.flat())),
      );
      const actual: unknown = fn(...args);
      if (expected instanceof Float64Array) {
        assert.deepEqual(
          actual,
          Array.from(expected, (v): number[] => [v]),
        );
      } else assert.ok(Object.is(actual, expected), name);
    }
  });
}
await test("Given module errors, when functions run, then Excel errors match", (): void => {
  for (const [name, args, code] of [
    [
      "solve",
      [
        2,
        [
          [1, 1],
          [1, 1],
        ],
        [[1, 2]],
      ],
      "#VALUE!",
    ],
    ["fundamental_matrix", [1, [[1]]], "#VALUE!"],
    ["stationary_distribution", [1, [[NaN]]], "#NUM!"],
    ["add", [1, 2, [[1]], [[1]]], "#VALUE!"],
    ["nper", [-1, -10, 100, 0, 0], "#NUM!"],
    ["fv", [-1, 10, -10, 100, 0], "#NUM!"],
    ["ipmt", [0, 0, 10, 100, 0, 0], "#NUM!"],
  ] as [string, Arg[], string][]) {
    assert.throws((): unknown => bound[name]?.(...args), { code }, name);
  }
});

await test("Given invalid integers, when part3 functions run, then NUM identifies the argument", (): void => {
  const inputs: [string, Arg[], number, string, number][] = [
    ["determinant", [1, [[2]]], 0, "n", 1],
    ["solve", [1, [[2]], [[4]]], 0, "n", 1],
    ["inverse", [1, [[2]]], 0, "n", 1],
    ["fundamental_matrix", [1, [[0.5]]], 0, "t", 1],
    ["expected_steps", [1, [[0.5]]], 0, "t", 1],
    ["absorption_probabilities", [1, 1, [[0.5]], [[0.5]]], 0, "t", 1],
    ["absorption_probabilities", [1, 1, [[0.5]], [[0.5]]], 1, "a", 1],
    ["is_row_stochastic", [1, [[1]], 0], 0, "n", 1],
    ["distribution_after", [1, [[1]], [[1]], 0], 0, "n", 1],
    ["distribution_after", [1, [[1]], [[1]], 0], 3, "steps", 0],
    ["stationary_distribution", [1, [[1]]], 0, "n", 1],
    ["add", [1, 1, [[2]], [[3]]], 0, "rows", 1],
    ["add", [1, 1, [[2]], [[3]]], 1, "cols", 1],
    ["multiply", [1, 1, 1, [[2]], [[3]]], 0, "m", 1],
    ["multiply", [1, 1, 1, [[2]], [[3]]], 1, "k", 1],
    ["multiply", [1, 1, 1, [[2]], [[3]]], 2, "p", 1],
    ["power", [1, [[2]], 0], 0, "n", 1],
    ["power", [1, [[2]], 0], 2, "e", 0],
    ["ipmt", [0.01, 1, 2.5, 100, 0, 0], 1, "per", 1],
    ["ppmt", [0.01, 1, 2.5, 100, 0, 0], 1, "per", 1],
  ];
  for (const [name, args, index, field, min] of inputs) {
    for (const value of [NaN, Infinity, -Infinity, -1, 0.5, 4294967296, min - 1]) {
      const invalid = [...args];
      invalid[index] = value;
      assert.throws(
        (): unknown => bound[name]?.(...invalid),
        (error: unknown): boolean =>
          error instanceof Error &&
          "code" in error &&
          error.code === "#NUM!" &&
          error.message.includes(field),
        `${name} ${field}=${String(value)}`,
      );
    }
  }
});
