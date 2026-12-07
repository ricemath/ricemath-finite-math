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
/** Data-row count of a fixture file, from tests/fixtures/MANIFEST (written by tools/oracle/gen_fixtures.py). */
export function manifestRows(file: string): number {
  const url = new URL("../../../tests/fixtures/MANIFEST", import.meta.url);
  const row = fields(url).find(
    (f): boolean => f.length === 1 && f[0]?.endsWith(`  tests/fixtures/${file}`) === true,
  );
  assert.ok(row?.[0], `MANIFEST has no row count for ${file}`);
  const count = Number(row[0].split("  ")[1]);
  assert.ok(Number.isInteger(count), `MANIFEST row count for ${file}`);
  return count;
}
export function results(): string[][] {
  const path = process.env.RICEMATH_FINITE_MATH_RESULTS;
  assert.ok(path, "RICEMATH_FINITE_MATH_RESULTS must name native fixture results");
  const rows = fields(path);
  const total = manifestRows("finite.tsv") + manifestRows("finite_f32.tsv");
  assert.deepEqual(rows.pop(), [`END ${String(total)}`]);
  assert.equal(rows.length, total);
  for (const row of rows) {
    assert.equal(row.length, 9);
    assert.equal(row[0], "R");
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  assert.equal(
    rows.filter((row): boolean => row[1] === "f32").length,
    manifestRows("finite_f32.tsv"),
  );
  return rows.filter((row): boolean => row[1] === "f64");
}
