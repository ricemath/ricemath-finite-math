import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function fromBits(hex: string): number {
  assert.match(hex, /^[0-9a-f]{16}$/);
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

export function toBits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function fields(path: string | URL): string[][] {
  return readFileSync(path, "utf8")
    .trim()
    .split(/\r?\n/)
    .filter((line): boolean => !line.startsWith("#"))
    .map((line): string[] => line.split("\t"));
}

export function results(): string[][] {
  const path = process.env.RICEMATH_FINITE_MATH_RESULTS;
  assert.ok(path, "RICEMATH_FINITE_MATH_RESULTS must name native fixture results");
  const rows = fields(path);
  assert.deepEqual(rows.pop(), ["END 6234"]);
  assert.equal(rows.length, 6234);
  for (const row of rows) {
    assert.equal(row.length, 9);
    assert.equal(row[0], "R");
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  assert.equal(rows.filter((row): boolean => row[1] === "f32").length, 3105);
  return rows.filter((row): boolean => row[1] === "f64");
}
