// Fresh independent TVM points through the wasm module: oracle tolerance and one ulp of Rust.
// Usage: node wasm/tests/fresh.mjs <module.wasm> <fresh_rust.tsv>
// fresh_rust.tsv is the oracle row (fields 0 to 7) plus the Rust result bits, written by capi/tests/fresh_parity.rs.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, FiniteMathError } from "../js/finite-math.js";

const view = new DataView(new ArrayBuffer(8));
const key = (type, v) => {
  let b;
  if (type === "f32") {
    view.setFloat32(0, v);
    b = BigInt(view.getUint32(0)) << 32n;
  } else {
    view.setFloat64(0, v);
    b = view.getBigUint64(0);
  }
  return b >> 63n ? ~b & 0xffffffffffffffffn : b | (1n << 63n);
};
const ulps = (type, a, b) => {
  const d = key(type, a) - key(type, b);
  return (d < 0n ? -d : d) >> (type === "f32" ? 32n : 0n);
};
const mapped = e => e instanceof FiniteMathError && e.status === 1 && e.input === "rate";

try {
  const m = await load(await WebAssembly.compile(await readFile(process.argv[2])));
  const counts = new Map();
  let wide = 0;
  for (const line of (await readFile(process.argv[3], "utf8")).trim().split("\n")) {
    const f = line.split("\t");
    assert.equal(f.length, 9, `row ${line}`);
    const [type, name, id] = f;
    view.setBigUint64(0, BigInt(`0x${f[8]}`));
    const want = view.getFloat64(0);
    const got = m[type].call(name, f[4].split(",").map(Number), f[3] === "begin" ? 1 : 0)[0];
    const eps = type === "f32" ? 2 ** -23 : 2 ** -52;
    const [o, scale, k] = [f[5], f[6], f[7]].map(Number);
    assert(Math.abs(got - o) <= k * eps * scale, `${type} ${name} ${id}: got ${got} oracle ${o}`);
    if (ulps(type, got, want) > 1n) {
      // Sum and solver functions may differ from Rust by more than one ulp (see docs/sverif/report.md).
      assert(["npv", "irr", "rate", "mirr"].includes(name) && Math.abs(got - want) <= k * eps * scale,
        `${type} ${name} ${id}: got ${got} rust ${want}`);
      wide++;
    }
    counts.set(`${type}/${name}`, (counts.get(`${type}/${name}`) ?? 0) + 1);
  }
  assert.equal(counts.size, 20, "function-type pairs");
  for (const [pair, n] of counts) assert.equal(n, 6, `${pair} points`);
  assert.throws(() => m.f64.fv(-1, 12, -100, -100), mapped);
  assert.throws(() => m.f32.fv(-1, 12, -100, -100), mapped);
  console.log(`wasm fresh: 120 points, ${wide} beyond one ulp of Rust (sum and solver functions), mapped errors checked`);
} catch (error) {
  console.error("wasm fresh failed:", error);
  process.exitCode = 1;
}
