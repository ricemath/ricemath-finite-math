// The C page docs/c-api.md: each C example is compiled, run, and its output is compared with the text block after it.
// Run: node capi/tests/page_examples.mjs [static library] (after cargo build --release -p ricemath-finite-math-capi).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const lib = process.argv[2] ?? join(root, "target", "release", "libricemath_finite_math_capi.a");
const text = readFileSync(join(root, "docs", "c-api.md"), "utf8");
const pairs = [...text.matchAll(/```c\n((?:(?!```)[\s\S])*)```\n\n```text\n((?:(?!```)[\s\S])*)```/g)];
assert(pairs.length >= 44, `expected 44 or more examples, found ${pairs.length}`);
const dir = mkdtempSync(join(tmpdir(), "c-api-page-"));
try {
  pairs.forEach((m, i) => {
    const body = m[1];
    const source = body.includes("int main")
      ? body
      : `#include "ricemath_finite_math.h"\n#include <stdio.h>\nint main(void)\n{\n${body}return 0;\n}\n`;
    const file = join(dir, `ex${i}.c`);
    writeFileSync(file, source);
    execFileSync("cc", ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", join(root, "capi", "include"),
      file, lib, "-ldl", "-lpthread", "-lm", "-o", join(dir, `ex${i}`)]);
    const out = execFileSync(join(dir, `ex${i}`), { encoding: "utf8" });
    assert.equal(out.trimEnd(), m[2].trimEnd(), `example ${i + 1}:\n${body}`);
  });
  console.log(`c-api page: ${pairs.length} examples match`);
} finally {
  rmSync(dir, { recursive: true, force: true });
}
