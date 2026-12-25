import assert from "node:assert/strict";
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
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
<<<<<<< HEAD
await test("Given JSDoc, when metadata is checked, then all 77 functions match", (): void => {
=======
await test("Given JSDoc, when metadata is checked, then all 76 functions match", (): void => {
>>>>>>> 6b0dbbaebc9ec09a0f53015b908ad4fa245b0e3d
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const json = readFileSync(join(dir, "excel/generated/functions.json"), "utf8");
  const data = JSON.parse(json) as { functions: { id: string; result: object }[] };
<<<<<<< HEAD
  assert.equal(data.functions.length, 77);
  assert.equal(new Set(data.functions.map((f): string => f.id)).size, 77);
=======
  assert.equal(data.functions.length, 76);
  assert.equal(new Set(data.functions.map((f): string => f.id)).size, 76);
>>>>>>> 6b0dbbaebc9ec09a0f53015b908ad4fa245b0e3d
  assert.deepEqual(data.functions.find((f): boolean => f.id === "SOLVE")?.result, {
    type: "number",
    dimensionality: "matrix",
  });
  const source = readFileSync(join(dir, "excel/src/register.ts"), "utf8");
  assert.deepEqual(
    [...source.matchAll(/^  ([A-Z_]+): (?:functions|uncertain|dated)\.\w+,/gm)]
      .map((m): string => m[1] ?? "")
      .sort(),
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
    ["0.1.2.0", "0.2.0.0"],
  ]) {
    assert.ok(from && to);
    writeFileSync(path, original.replace(from, to));
    assert.notEqual(run(dir, "check-manifest").status, 0, to);
  }
});
await test("Given build tools, when built, then resources and wrapper imports work", (): void => {
  const dir = sandbox(),
    out = join(dir, "dist");
  cpSync(new URL("wasm/js", root), join(dir, "wasm/js"), { recursive: true });
  const result = run(dir, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  assert.match(String(result.stdout), /SKIPPED:.*wasm/);
  const paths = "register functions engine"
    .split(" ")
    .map((name): string => `excel/src/${name}.js`);
  paths.push(
    "wasm/js/finite-math.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  );
  for (const path of paths) {
    assert.ok(existsSync(join(out, path)), path);
  }
  const wasm = process.env.RICEMATH_FINITE_MATH_WASM;
  if (!wasm) return;
  const script = `
    import assert from 'node:assert/strict';
    import { readFileSync } from 'node:fs';
    const registered = new Map(); let ready;
    globalThis.Office = { onReady: (fn) => (ready = fn()) };
    globalThis.CustomFunctions = { associate: (id, fn) => registered.set(id, fn),
      ErrorCode: { invalidNumber: 'NUM', notAvailable: 'NA', invalidValue: 'VALUE' },
      Error: class extends Error { constructor(code, message) { super(message); this.code = code; } } };
    globalThis.fetch = async () => ({ ok: true, arrayBuffer: () => readFileSync(process.argv[1]) });
    await import(process.argv[2]); await ready;
<<<<<<< HEAD
    assert.equal(registered.size, 77);
=======
    assert.equal(registered.size, 76);
>>>>>>> 6b0dbbaebc9ec09a0f53015b908ad4fa245b0e3d
    assert.equal(registered.get('FV')(0, 10, -10, 100, 0), -0);
    assert.throws(() => registered.get('FV')(-1, 10, -10, 100, 0), { code: 'NUM' });
    assert.throws(() => registered.get('SOLVE')(1, [[0]], [[1]]), { code: 'VALUE' });
  `;
  const smoke = spawnSync(
    process.execPath,
    ["--input-type=module", "-e", script, wasm, join(out, "excel/src/register.js")],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(smoke.status, 0, smoke.stderr);
});
