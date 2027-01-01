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
