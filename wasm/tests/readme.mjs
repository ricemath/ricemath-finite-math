// The npm page wasm/js/README.md: its sections and links are right, and each example runs and prints the text after it.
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
    "# @ricemath/finite-math", "## Install", "## Quick start", "## Functions", "## Errors",
    "## Number types", "## Accuracy", "## Measured inputs", "## Release notes", "## Help", "## Technical notes",
  ];
  const got = [];
  let fence = false;
  for (const line of lines) {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && /^#{1,2} /.test(line)) got.push(line);
  }
  assert.deepEqual(got, want);
});

test("every link is an https link or a link inside the page", () => {
  for (const [i, line] of lines.entries()) {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert(m[1].startsWith("https://") || m[1].startsWith("#"), `line ${i + 1}: link ${m[1]}`);
    }
  }
});

test("each function has a section with the parts of the row", () => {
  const sections = text.split(/^### `/m).slice(1);
  assert(sections.length >= 42, `found ${sections.length} sections`);
  for (const s of sections) {
    for (const part of ["In plain words:", "Call:", "Inputs:", "Result:", "Errors:", "Example:", "Method:"]) {
      assert(s.includes(`**${part}**`), `section ${s.split("`")[0]} has no ${part}`);
    }
  }
});

test("each example that has an output block runs and prints that output", () => {
  const pairs = [...text.matchAll(/```js\n((?:(?!```)[\s\S])*)```\n\n```text\n((?:(?!```)[\s\S])*)```/g)];
  assert(pairs.length >= 42, `found ${pairs.length} examples`);
  if (!existsSync(join(pkgDir, "finite-math.wasm"))) {
    execFileSync("bash", [join(root, "wasm", "build-npm.sh")], { cwd: root, stdio: "ignore" });
  }
  const entry = pathToFileURL(join(pkgDir, "finite-math.js")).href;
  const dir = mkdtempSync(join(tmpdir(), "finite-math-readme-"));
  try {
    pairs.forEach((m, i) => {
      const program = m[1].replace('"@ricemath/finite-math"', JSON.stringify(entry));
      assert(program.includes(entry), `example ${i + 1}: the import was replaced`);
      const file = join(dir, `example${i}.mjs`);
      writeFileSync(file, program);
      const out = execFileSync(process.execPath, [file], { encoding: "utf8" });
      assert.equal(out.trimEnd(), m[2].trimEnd(), `example ${i + 1}:\n${m[1]}`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
