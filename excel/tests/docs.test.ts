import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const document = readFileSync(join(root, "docs/excel.md"), "utf8");
const wasmPath = process.env.RICEMATH_FINITE_MATH_WASM;
assert.ok(wasmPath, "RICEMATH_FINITE_MATH_WASM must name the wasm module");
const actual = execFileSync(
  process.execPath,
  ["--experimental-strip-types", join(root, "excel/examples/example.ts"), wasmPath],
  { cwd: root, encoding: "utf8" },
);

function markedBlock(text: string): string {
  const match =
    /<!-- expected output of excel\/examples\/example\.ts -->\s*```text\n([\s\S]*?)```/.exec(text);
  assert.ok(match, "docs/excel.md: missing expected output");
  const block = match[1];
  assert.ok(block, "docs/excel.md: empty expected output");
  return block;
}

function lineAt(lines: readonly string[], index: number): string {
  const line = lines[index];
  if (line === undefined) {
    throw new Error(`docs/excel.md: output line ${String(index + 1)} is missing or extra`);
  }
  return line;
}

function compareLines(expected: string, found: string): void {
  const wanted = expected.split("\n");
  const got = found.split("\n");
  const count = Math.max(wanted.length, got.length);
  for (let index = 0; index < count; index += 1) {
    const left = lineAt(wanted, index);
    const right = lineAt(got, index);
    const line = String(index + 1);
    assert.equal(
      right,
      left,
      `docs/excel.md: output line ${line} differs: expected ${JSON.stringify(left)}, got ${JSON.stringify(right)}`,
    );
  }
}

function functionIds(json: string): string[] {
  const ids: string[] = [];
  for (const match of json.matchAll(/"id": "([A-Z0-9_]+)"/g)) {
    const id = match[1];
    if (id !== undefined) ids.push(id);
  }
  return ids;
}

await test("Given the head, when the example runs, then the marked block matches", (): void => {
  compareLines(markedBlock(document), actual);
});

await test("Given a change of one output line, when compared, then the failure names the line", (): void => {
  const block = markedBlock(document);
  const newline = block.indexOf("\n");
  assert.ok(newline > 0, "expected output needs more than one line");
  const changed = document.replace(block, `changed output line${block.slice(newline)}`);
  assert.notEqual(changed, document);
  assert.throws(
    (): void => {
      compareLines(markedBlock(changed), actual);
    },
    (error: unknown): boolean =>
      error instanceof Error && error.message.includes("output line 1 differs"),
  );
});

await test("Given the document, when the ts block is read, then it equals the example source", (): void => {
  const source = readFileSync(join(root, "excel/examples/example.ts"), "utf8");
  const blocks = [...document.matchAll(/```ts\n([\s\S]*?)```/g)].map((match): string => {
    const block = match[1];
    assert.ok(block !== undefined, "docs/excel.md: empty ts block");
    return block;
  });
  assert.ok(
    blocks.includes(source),
    "docs/excel.md: ts block differs from excel/examples/example.ts",
  );
});

await test("Given functions.json, when the document is read, then every id is named", (): void => {
  const json = readFileSync(join(root, "excel/generated/functions.json"), "utf8");
  const ids = functionIds(json);
  assert.ok(ids.length >= 42, "functions.json should name the custom functions");
  for (const id of ids) {
    assert.match(document, new RegExp(`(?:^|[^A-Z0-9_])${id}(?=[^A-Z0-9_]|$)`), id);
  }
});

await test("Given the document, when read, then the sections, sideload steps and no TODO are present", (): void => {
  for (const heading of [
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Technical notes",
    "### How it works",
    "### Lint and tests",
  ]) {
    assert.ok(document.includes(heading), heading);
  }
  assert.match(document, /Do the sideload steps by hand on your computer/);
  assert.equal(document.includes("TODO"), false);
});

await test("Given README.md, when the language section is read, then it links the Excel add-in", (): void => {
  const readme = readFileSync(join(root, "README.md"), "utf8");
  const languages = readme.split("\n").find((line) => line.startsWith("**Languages:**"));
  assert.ok(
    languages?.includes(
      "[Excel](https://github.com/ricemath/ricemath-finite-math/blob/main/docs/excel.md)",
    ),
    "README Languages line links Excel",
  );
});
