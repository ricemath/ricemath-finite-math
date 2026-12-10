// The npm page wasm/js/README.md: its Node example runs, its sections and links are right.
// Run: node --test wasm/tests/readme.mjs (offline; under 1 minute when the Rust build is cached).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const text = readFileSync(join(pkgDir, "README.md"), "utf8");
const lines = text.split("\n");

test("the sections are in the order of the row", () => {
  const want = [
    "# @ricemath/finite-math", "## Install", "## Example (Node)", "## Example (browser)",
    "## Functions", "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence",
  ];
  const got = [];
  let fence = false;
  for (const line of lines) {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && /^#{1,2} /.test(line)) got.push(line);
  }
  assert.deepEqual(got, want);
});

test("every link starts with https://", () => {
  for (const [i, line] of lines.entries()) {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert(m[1].startsWith("https://"), `line ${i + 1}: link ${m[1]} must start with https://`);
    }
    for (const m of line.matchAll(/\b(?:https?|ftp):\/\/\S+/g)) {
      assert(m[0].startsWith("https://"), `line ${i + 1}: link ${m[0]} must start with https://`);
    }
  }
});

test("no line names ricemath-finite-math-rust", () => {
  for (const [i, line] of lines.entries()) {
    assert(!line.includes("ricemath-finite-math-rust"), `line ${i + 1} names ricemath-finite-math-rust: ${line}`);
  }
});

test("the first Node example prints the output of its comments", () => {
  const start = lines.indexOf("## Example (Node)");
  assert(start >= 0, "section Example (Node)");
  const open = lines.findIndex((l, i) => i > start && l === "```js");
  const close = lines.findIndex((l, i) => i > open && l === "```");
  assert(open > start && close > open, "a js code block in the section");
  const code = lines.slice(open + 1, close);
  const mark = code.indexOf("// Expected output:");
  assert(mark >= 0, "an '// Expected output:' comment");
  const expected = code.slice(mark + 1).map(l => l.replace(/^\/\/ ?/, "")).join("\n");
  if (!existsSync(join(pkgDir, "finite-math.wasm"))) {
    execFileSync("bash", [join(root, "wasm", "build-npm.sh")], { cwd: root, stdio: "ignore" });
  }
  const dir = mkdtempSync(join(tmpdir(), "finite-math-readme-"));
  try {
    const entry = pathToFileURL(join(pkgDir, "finite-math.js")).href;
    const program = code.slice(0, mark).join("\n").replace('"@ricemath/finite-math"', JSON.stringify(entry));
    assert(program.includes(entry), "the import was replaced");
    const file = join(dir, "example.mjs");
    writeFileSync(file, program);
    const out = execFileSync(process.execPath, [file], { encoding: "utf8" });
    assert.equal(out.trimEnd(), expected.trimEnd());
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
