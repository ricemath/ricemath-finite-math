import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { load, FiniteMathError } from "../js/finite-math.js";

try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], "module imports");
  const m = await load(module);
  const view = new DataView(new ArrayBuffer(8));
  const fromBits = hex => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  };
  const toBits = value => {
    view.setFloat64(0, value);
    return view.getBigUint64(0).toString(16).padStart(16, "0");
  };
  const counts = { f64: 0, f32: 0 };
  const seen = new Set();
  const zeroPeriodSchedules = new Set();
  const differences = [];
  let end;
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    assert.equal(end, undefined, "data after END");
    if (line.startsWith("END ")) {
      assert.match(line, /^END [0-9]+$/);
      end = Number(line.slice(4));
      continue;
    }
    const f = line.split("\t");
    assert.equal(f.length, 9, "R columns");
    const [marker, type, name, caseId, when, args, status, results, input] = f;
    assert.equal(marker, "R");
    assert(Object.hasOwn(counts, type), `unknown precision ${type}`);
    assert(m.functionNames.includes(name), `unknown function ${name}`);
    assert(["0", "1"].includes(when), "timing");
    counts[type]++;
    seen.add(name);
    if (name === "schedule" && caseId === "41") {
      assert.equal(status, "1", `${type} schedule case 41 native status`);
      assert.equal(input, "nper", `${type} schedule case 41 native input`);
      zeroPeriodSchedules.add(type);
    }
    let gotStatus = 0, gotInput = "", got = [];
    try {
      got = Array.from(m[type].call(name, args.split(",").map(fromBits), Number(when)), toBits);
    } catch (error) {
      if (!(error instanceof FiniteMathError)) throw error;
      gotStatus = error.status;
      gotInput = error.input;
    }
    const mismatch = gotStatus !== Number(status) ? `status ${gotStatus} != ${status}`
      : gotStatus === 0 ? (got.join(",") === results ? "" : `result bits ${got.join(",")} != ${results}`)
      : gotInput === (input === "-" ? "" : input) ? "" : `input ${gotInput} != ${input}`;
    if (mismatch) differences.push(`${type} ${name} case ${caseId}: ${mismatch}`);
  }
  const n = counts.f64 + counts.f32;
  assert.equal(n, end, "END row count");
  assert.equal(n, 7040, "total rows");
  assert.equal(counts.f64, 3532, "f64 rows");
  assert.equal(counts.f32, 3508, "f32 rows");
  assert.deepEqual([...zeroPeriodSchedules].sort(), ["f32", "f64"], "schedule case 41 coverage");
  assert.equal(m.functionNames.length, 50, "function count");
  for (const name of m.functionNames.slice(0, 42)) assert(seen.has(name), `no R line for ${name}`);
  if (differences.length) {
    console.error(differences.slice(0, 20).join("\n"));
    throw new Error(`${differences.length} fixture differences`);
  }
  let checks = 0;
  const check = action => { action(); checks++; };
  check(() => assert.equal(m.f64.fv(0, 12, -100, -100), 1300));
  check(() => assert.deepEqual(Array.from(m.f64.add(2, 2, [4, 3, 6, 3], [1, -2, 0.5, 7])), [5, 1, 6.5, 10]));
  check(() => assert.equal(m.f64.isRowStochastic(2, [0.9, 0.1, 0.5, 0.5], 0.0001), true));
  check(() => {
    const schedule = m.f64.schedule(0, 2, 100);
    assert.equal(schedule.length, 2);
    assert.equal(schedule[1].payment, 50);
    assert.equal(schedule[1].balance, 0);
  });
  for (const api of [m.f64, m.f32]) {
    const scalar = (member, name, args, flat) => check(() => assert.equal(api[member](...args), api.call(name, flat)[0]));
    scalar("ipmt", "ipmt", [0.01, 1, 12, 1000, 0], [0.01, 1, 12, 1000, 0]);
    scalar("npv", "npv", [0.1, [-100, 60, 60]], [0.1, -100, 60, 60]);
    scalar("mirr", "mirr", [[-100, 60, 60], 0.05, 0.1], [0.05, 0.1, -100, 60, 60]);
    scalar("compoundAmount", "compound_amount", [100, 0.05, 12, 2], [100, 0.05, 12, 2]);
    scalar("determinant", "determinant", [2, [4, 3, 6, 3]], [2, 4, 3, 6, 3]);
    check(() => assert.deepEqual(api.distributionAfter(2, [0.9, 0.1, 0.5, 0.5], [1, 0], 2),
      api.call("distribution_after", [2, 2, 0.9, 0.1, 0.5, 0.5, 1, 0])));
  }
  check(() => assert.throws(() => m.f64.fv(-1, 12, -100, -100),
    e => e instanceof FiniteMathError && e.status === 1 && e.input === "rate"));
  check(() => assert.throws(() => m.f64.fv(0, 12, -100, -100, "middle"),
    e => e instanceof FiniteMathError && e.status === 100));
  const cargo = await readFile(new URL("../../Cargo.toml", import.meta.url), "utf8");
  check(() => assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]));
  console.log(`wasm replay: ${n} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error("wasm replay failed:", error);
  process.exitCode = 1;
}
