import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, FiniteMathError } from "../js/finite-math.js";

const bytes = readFileSync(process.env.RICEMATH_FINITE_MATH_WASM ?? "target/wasm32-unknown-unknown/release/ricemath_finite_math_wasm.wasm");
const module = await load(bytes);
const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");
const lines = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8").trimEnd().split("\n");
const columns = lines.shift().split("\t");
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

test("Given the index, when coverage runs, then every form exists or has a technical exclusion", () => {
  for (const line of lines) {
    const row = Object.fromEntries(line.split("\t").map((v, i) => [columns[i], v]));
    for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"], ["integer", "I64"]]) {
      const member = camel(row.function) + suffix;
      for (const api of [module.f64, module.f32]) {
        if (row[column] === "-") assert.equal(api[member], undefined, member);
        else assert(typeof api[member] === "function" || page.includes(`| ${row.function} | ${suffix} |`), `${member}: missing form and exclusion`);
      }
    }
  }
});

test("Given rounded ratio inputs, when converting boundaries, then lossy integers and invalid fractions fail", () => {
  for (const api of [module.f64, module.f32]) {
    assert.throws(() => api.simpleInterestRatio(9007199254740993n, 1n, 1n), FiniteMathError);
    assert.throws(() => api.simpleInterestRatio({ num: 1n, den: 0n }, 1n, 1n), FiniteMathError);
    assert.throws(() => api.simpleInterestRatio(1n << 63n, 1n, 1n), FiniteMathError);
    assert.throws(() => api.simpleInterestF32(Number.MAX_VALUE, 1, 1), FiniteMathError);
    assert.equal(api.simpleInterestRatio(100n, { num: 1n, den: 20n }, 2n), 10);
  }
});

// Index rows without examples use the existing generated fixtures or documented binding examples.
const fixtureRows = readFileSync(new URL("../../tests/fixtures/finite_f32.tsv", import.meta.url), "utf8")
  .split("\n").filter(line => line && !line.startsWith("#")).map(line => line.split("\t"));
function matrixArgs(name, flat) {
  const [n, second, third] = flat;
  if (name === "add") return [n, second, flat.slice(2, 2 + n * second), flat.slice(2 + n * second)];
  if (name === "multiply") return [n, second, third, flat.slice(3, 3 + n * second), flat.slice(3 + n * second)];
  if (name === "power") return [n, flat.slice(2), second];
  if (name === "solve") return [n, flat.slice(1, 1 + n * n), flat.slice(1 + n * n)];
  if (name === "distribution_after") return [n, flat.slice(2, 2 + n * n), flat.slice(2 + n * n), second];
  if (name === "absorption_probabilities") return [n, second, flat.slice(2, 2 + n * n), flat.slice(2 + n * n)];
  return [n, flat.slice(1)];
}
for (const name of ["fundamental_matrix", "expected_steps", "absorption_probabilities", "determinant", "solve", "inverse", "distribution_after", "stationary_distribution", "add", "multiply", "power"]) {
  test(`Given generated matrix inputs, when ${name}F32 runs, then native f32 results agree`, () => {
    const row = fixtureRows.find(row => row[0] === name && !row[4].startsWith("err:"));
    assert(row, name);
    const args = matrixArgs(name, row[3].split(",").map(Number));
    for (const api of [module.f64, module.f32]) {
      assert.deepEqual(api[camel(name) + "F32"](...args), module.f32[camel(name)](...args));
    }
  });
}
const terms = { principal: 1000, ratePercentPerYear: 6, paymentsPerYear: 12, payments: 12, fees: 0 };
const otherShapes = [
  ["xnpv", [0.1, [-100, 110], [0, 365]]],
  ["xnpvWith", [0.1, [-100, 110], [0, 360], 360]],
  ["xirr", [[-100, 110], [0, 365]]],
  ["xirrAll", [[-100, 110], [0, 365], -0.5, 1]],
  ["dayCountFactor", [[2027, 1, 1], [2027, 2, 1], "Actual/365"]],
  ["loanCompare", [{ a: terms, b: { ...terms, fees: 10 } }]],
  ["savingsGoal", [{ target: 10000, startBalance: 0, ratePercentPerYear: 0, depositsPerYear: 12, deposits: 40 }]],
];
for (const [name, args] of otherShapes) {
  test(`Given a binding example, when ${name}F32 runs, then native f32 results agree`, () => {
    for (const api of [module.f64, module.f32]) {
      assert.deepEqual(api[name + "F32"](...args), module.f32[name](...args));
    }
  });
}

test("Given integral fractions, when conversion reduces them, then inexact integers cannot bypass validation", () => {
  assert.throws(() => module.f64.simpleInterestRatio({ num: 18014398509481986n, den: 2n }, 1n, 1n), FiniteMathError);
  assert.equal(module.f64.simpleInterestRatio({ num: -100n, den: -1n }, 1n, 2n), 200);
  assert.equal(module.f64.simpleInterestRatio(9007199254740992n, 1n, 1n), 9007199254740992);
  assert.throws(() => module.f64.simpleInterestI64(9007199254740993n, 1n, 1n), FiniteMathError);
  assert.throws(() => module.f64.simpleInterestRatio({ num: 1n, den: 1n << 63n }, 1n, 1n), FiniteMathError);
  assert.throws(() => module.f64.simpleInterestRatio({ num: 1, den: 2 }, 1n, 1n), FiniteMathError);
});
