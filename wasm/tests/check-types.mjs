import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import * as wrapper from "../js/finite-math.js";

try {
  const js = await readFile(new URL("../js/finite-math.js", import.meta.url), "utf8");
  const types = await readFile(new URL("../js/finite-math.d.ts", import.meta.url), "utf8");
  const equalNames = (a, b, label) => assert.deepEqual([...a].sort(), [...b].sort(), label);
  assert(!/^export\s+(?:\{|default\b)/m.test(js), "unsupported export form");
  const values = [...js.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(m => m[1]);
  equalNames(values, Object.keys(wrapper), "JavaScript value exports");
  const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  equalNames(values, declarations.filter(m => !["interface", "type"].includes(m[1])).map(m => m[2]), "declaration value exports");
  function members(name) {
    const body = types.match(new RegExp(String.raw`export interface ${name} \{([\s\S]*?)^\}`, "m"));
    assert(body, `missing interface ${name}`);
    return [...new Set([...body[1].matchAll(/^\s*([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)].map(m => m[1]))];
  }
  const m = await wrapper.load(await readFile(process.argv[2]));
  const functions = members("Functions");
  equalNames(functions, Object.keys(m.f64), "Functions vs f64 members");
  equalNames(functions, Object.keys(m.f32), "Functions vs f32 members");
  const root = members("FiniteMath");
  equalNames(root, Object.keys(m), "FiniteMath members");
  const pkg = JSON.parse(await readFile(new URL("../js/package.json", import.meta.url), "utf8"));
  assert(!Object.hasOwn(pkg, "private"), "package must not be private");
  assert.equal(pkg.name, "@ricemath/finite-math", "package.name");
  assert.equal(pkg.type, "module", "package.type");
  assert(!Object.hasOwn(pkg, "dependencies"), "package must have no dependencies field");
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${functions.length * 2 + root.length} members match`);
} catch (error) {
  console.error("types check failed:", error);
  process.exitCode = 1;
}
