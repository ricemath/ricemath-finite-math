// Fresh independent TVM points through the wasm module: oracle tolerance and one ulp of Rust.
// Usage: node wasm/tests/fresh.mjs <module.wasm> <fresh_points.tsv> <fresh_rust.tsv>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { load, FiniteMathError } from "../js/finite-math.js";

const TVM = new Set(["fv", "pv", "pmt", "nper", "rate", "ipmt", "ppmt", "npv", "irr", "mirr"]);
const view = new DataView(new ArrayBuffer(8));
const key64 = v => {
  view.setFloat64(0, v);
  const b = view.getBigUint64(0);
  return b >> 63n ? ~b & 0xffffffffffffffffn : b | (1n << 63n);
};
const key32 = v => {
  view.setFloat32(0, v);
  const b = view.getUint32(0);
  return BigInt(b >>> 31 ? ~b >>> 0 : (b | 0x80000000) >>> 0);
};
const ulps = (type, a, b) => {
  const [x, y] = type === "f32" ? [key32(a), key32(b)] : [key64(a), key64(b)];
  return x > y ? x - y : y - x;
};
const numbers = text => text.split(",").map(Number);

try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  const m = await load(module);
  const fresh = (await readFile(process.argv[3], "utf8")).split("\n");
  const rust = new Map();
  for (const line of (await readFile(process.argv[4], "utf8")).trim().split("\n")) {
    const f = line.split("\t");
    assert.equal(f.length, 4, `rust row ${line}`);
    view.setBigUint64(0, BigInt(`0x${f[3]}`));
    rust.set(`${f[0]}/${f[1]}/${f[2]}`, view.getFloat64(0));
  }
  const counts = new Map();
  let wide = 0;
  fresh.forEach((line, i) => {
    const f = line.split("\t");
    if (i < 2 || f.length < 8 || !TVM.has(f[1]) || f[2] === "underflow") return;
    const [type, name, id] = f;
    const got = m[type].call(name, numbers(f[4]), f[3] === "begin" ? 1 : 0)[0];
    const eps = type === "f32" ? 2 ** -23 : 2 ** -52;
    const o = Number(f[5]), scale = Number(f[6]), k = Number(f[7]);
    assert(Math.abs(got - o) <= k * eps * scale, `${type} ${name} ${id}: got ${got} oracle ${o}`);
    const want = rust.get(`${type}/${name}/${id}`);
    assert.notEqual(want, undefined, `${type} ${name} ${id}: no Rust result`);
    if (ulps(type, got, want) > 1n) {
      // Sum and solver functions may differ from Rust by more than one ulp (see docs/sverif/report.md).
      assert(["npv", "irr", "rate", "mirr"].includes(name) && Math.abs(got - want) <= k * eps * scale,
        `${type} ${name} ${id}: got ${got} rust ${want}`);
      wide++;
    }
    counts.set(`${type}/${name}`, (counts.get(`${type}/${name}`) ?? 0) + 1);
  });
  assert.equal(counts.size, 20, "function-type pairs");
  for (const [pair, n] of counts) assert.equal(n, 6, `${pair} points`);
  assert.throws(() => m.f64.fv(-1, 12, -100, -100),
    e => e instanceof FiniteMathError && e.status === 1 && e.input === "rate");
  assert.throws(() => m.f32.fv(-1, 12, -100, -100),
    e => e instanceof FiniteMathError && e.status === 1 && e.input === "rate");
  console.log(`wasm fresh: 120 points, ${wide} beyond one ulp of Rust (sum and solver functions), mapped errors checked`);
} catch (error) {
  console.error("wasm fresh failed:", error);
  process.exitCode = 1;
}
