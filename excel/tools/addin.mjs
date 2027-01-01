import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const assets = ["excel/src/functions.html", "excel/generated/functions.json", "manifest.xml"];
function shape(type) {
  type = type.trim();
  if (type === "Range" || type === "number[][]")
    return { type: "number", dimensionality: "matrix" };
  if (type === "string[][]") return { type: "string", dimensionality: "matrix" };
  if (type === "(number | string)[][]" || type === "FractionRange")
    return { type: "any", dimensionality: "matrix" };
  if (!["number", "boolean", "string"].includes(type)) fail(`Unsupported type: ${type}`);
  return { type, dimensionality: "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([^\{]+)\{/g,
    )) {
      const [, block, name, args, result] = match;
      if (!block.includes("@customfunction")) continue;
      const doc = block.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1] ?? fail(`${name}: missing id`);
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${id}: missing description`);
      const params = [...doc.matchAll(/@param\s+(\w+)([^@]*)/g)];
      const parameters = args
        .split(",")
        .map((arg) => arg.trim())
        .filter(Boolean)
        .map((arg) => {
          const [key, type] = arg.split(":").map((s) => s.trim());
          const text = params
            .find((p) => p[1] === key)?.[2]
            .trim()
            .replace(/\s+/g, " ");
          if (!text) fail(`${id}: missing @param text for ${key}`);
          return { name: key, description: text, ...shape(type) };
        });
      if (params.length !== parameters.length) fail(`${id}: unexpected @param`);
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return functions;
}
function functionsJson(check) {
  const functions = metadata();
  const text = JSON.stringify({ functions }, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (check) {
    const actual = existsSync(join(root, path)) ? read(path) : "";
    if (actual === text) return;
    const lines = text.split("\n"),
      previous = actual.split("\n");
    const line = lines.findIndex((value, i) => value !== previous[i]);
    const index = line < 0 ? lines.length : line;
    const prefix = lines.slice(0, index + 1).join("\n");
    const id = [...prefix.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? functions[0].id;
    fail(`${id}: ${path} differs at line ${index + 1}`);
  }
  mkdirSync(join(root, "excel/generated"), { recursive: true });
  writeFileSync(join(root, path), text);
}
// Parse the manifest's XML subset; reject declarations with entities or DTDs.
function xmlTags(xml) {
  const tags = [],
    stack = [];
  const clean = xml.replace(/<!--[^]*?-->/g, "").replace(/^<\?xml[^?]*\?>\s*/, "");
  let end = 0,
    roots = 0;
  for (const m of clean.matchAll(/<([^<>]+)>/g)) {
    if (clean.slice(end, m.index).includes("<")) fail("Malformed XML");
    if (!stack.length && clean.slice(end, m.index).trim()) fail("Text outside XML root");
    end = m.index + m[0].length;
    const tag = /^\/?([\w:.-]+)([\s\S]*?)(\/?)$/.exec(m[1]) ?? fail("Malformed XML tag");
    const [, name, rest, self] = tag;
    const attrs = [...rest.matchAll(/([\w:.-]+)\s*=\s*(["'])([^<>]*?)\2/g)];
    if (rest.replace(/([\w:.-]+)\s*=\s*(["'])([^<>]*?)\2/g, "").trim())
      fail("Malformed XML attributes");
    if (new Set(attrs.map((a) => a[1])).size !== attrs.length) fail("Duplicate XML attribute");
    if (m[1].startsWith("/")) {
      if (rest || self || stack.pop() !== name) fail("Mismatched XML closing tag");
    } else {
      if (!stack.length) roots++;
      tags.push({ name, attrs: Object.fromEntries(attrs.map((a) => [a[1], a[3]])) });
      if (!self) stack.push(name);
    }
  }
  if (
    stack.length ||
    roots !== 1 ||
    clean.slice(end).trim() ||
    /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(clean)
  )
    fail("Malformed XML document");
  return tags;
}
function checkManifest(out) {
  const xml = read("excel/manifest.xml"),
    tags = xmlTags(xml);
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml)) fail("Invalid manifest Id");
  if (!xml.includes(`<Version>${version}</Version>`)) fail("Manifest Version mismatch");
  const ns = tags.find((t) => t.name === "bt:String" && t.attrs.id === "Namespace");
  if (ns?.attrs.DefaultValue !== "FINITEMATH") fail("Invalid FINITEMATH namespace");
  const urls = tags.filter((t) => t.name === "bt:Url");
  for (const t of tags.filter((t) => t.attrs.resid)) {
    if (![...urls, ns].some((u) => u?.attrs.id === t.attrs.resid))
      fail(`Missing resource ${t.attrs.resid}`);
  }
  for (const t of tags.filter(
    (t) => t.name === "bt:Url" || (t.name === "SourceLocation" && !t.attrs.resid),
  )) {
    const url = new URL(t.attrs.DefaultValue);
    const path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      ![...assets, "excel/src/register.js"].includes(path)
    )
      fail(`Missing build resource ${url}`);
    const source =
      path === "manifest.xml" ? "excel/manifest.xml" : path.replace(/register\.js$/, "register.ts");
    if (!existsSync(join(out ?? root, out ? path : source))) fail(`Missing manifest file ${path}`);
  }
}
function build(destination) {
  if (!destination) fail("build requires an output directory");
  functionsJson(true);
  checkManifest();
  const out = resolve(destination);
  execFileSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  for (const path of [...assets, "wasm/js/finite-math.js", "excel/package.json"]) {
    const target = join(out, path);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(join(root, path === "manifest.xml" ? "excel/manifest.xml" : path), target);
  }
  const module = "ricemath_finite_math_wasm.wasm";
  const wasm = join(root, "target/wasm", module);
  if (existsSync(wasm)) copyFileSync(wasm, join(out, "excel/src", module));
  else console.log(`Absent file: ${module} is not built`);
  checkManifest(out);
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
