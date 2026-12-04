import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "finite-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given JSDoc, when metadata is checked, then all 42 functions match", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const json = readFileSync(join(dir, "excel/generated/functions.json"), "utf8");
  const data = JSON.parse(json) as { functions: { id: string; result: object }[] };
  assert.equal(data.functions.length, 42);
  assert.equal(new Set(data.functions.map((f): string => f.id)).size, 42);
  assert.deepEqual(data.functions.find((f): boolean => f.id === "SOLVE")?.result, {
    type: "number",
    dimensionality: "matrix",
  });
  const source = readFileSync(join(dir, "excel/src/register.ts"), "utf8");
  assert.deepEqual(
    [...source.matchAll(/^  ([A-Z_]+): functions\.\w+,/gm)].map((m): string => m[1] ?? "").sort(),
    data.functions.map((f): string => f.id).sort(),
  );
});
await test("Given changed parameter text, when checked, then the function and first differing line are reported without writing", (): void => {
  const dir = sandbox();
  const path = join(dir, "excel/src/functions.ts");
  writeFileSync(
    path,
    readFileSync(path, "utf8").replace("Finite decimal rate", "Changed decimal rate"),
  );
  const before = readFileSync(join(dir, "excel/generated/functions.json"), "utf8");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /SCHEDULE.*line \d+/);
  assert.equal(readFileSync(join(dir, "excel/generated/functions.json"), "utf8"), before);
});
await test("Given missing JSDoc text, when generated, then the function is named", (): void => {
  for (const text of [
    "Loan payments at period end, without currency rounding.",
    "Finite decimal rate per payment period, greater than -1.",
  ]) {
    const dir = sandbox();
    const path = join(dir, "excel/src/functions.ts");
    writeFileSync(path, readFileSync(path, "utf8").replace(text, ""));
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /SCHEDULE/);
  }
});
await test("Given a manifest, when checked, then namespace, resources, XML and version are validated", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  const path = join(dir, "excel/manifest.xml");
  const original = readFileSync(path, "utf8");
  for (const [from, to] of [
    ["FINITEMATH", "WRONG"],
    ["functions.html", "missing.html"],
    ["</Hosts>", "</Wrong>"],
    ["0.1.0.0", "0.2.0.0"],
  ]) {
    assert.ok(from && to);
    writeFileSync(path, original.replace(from, to));
    assert.notEqual(run(dir, "check-manifest").status, 0, to);
  }
});
