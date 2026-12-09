// The npm package @ricemath/finite-math, as installed from an `npm pack` tarball.
// Run: node --test wasm/tests/package.mjs (offline; under 1 minute when the Rust build is cached).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkgDir = join(root, "wasm", "js");
const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
const work = mkdtempSync(join(tmpdir(), "finite-math-npm-"));
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

/** @type {{files: {path: string}[], filename: string}} */
let packed;
let installed;
let wasmBytes;

before(() => {
  run("bash", [join(root, "wasm", "build-npm.sh")], root);
  packed = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], pkgDir))[0];
  const app = join(work, "app");
  mkdirSync(app);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "app", private: true, type: "module" }));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, packed.filename)], app);
  installed = createRequire(join(app, "package.json")).resolve("@ricemath/finite-math");
  wasmBytes = readFileSync(join(installed, "..", "finite-math.wasm"));
});
after(() => rmSync(work, { recursive: true, force: true }));

test("build-npm.sh output: the module and the licence files are in wasm/js/", () => {
  for (const f of ["finite-math.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert(existsSync(join(pkgDir, f)), `missing wasm/js/${f}`);
  }
  for (const f of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.equal(readFileSync(join(pkgDir, f), "utf8"), readFileSync(join(root, f), "utf8"), f);
  }
});

test("package.json: public, version of the root Cargo.toml, files list", () => {
  assert(!Object.hasOwn(pkg, "private"), "no private key");
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const version = cargo.match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
  assert(version, "root Cargo.toml version");
  assert.equal(pkg.version, version[1]);
  assert.deepEqual([...pkg.files].sort(), [
    "LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "README.md",
    "finite-math.d.ts", "finite-math.js", "finite-math.wasm",
  ]);
  assert.deepEqual(pkg.publishConfig, { access: "public" });
  assert.equal(pkg.name, "@ricemath/finite-math");
});

// Checks the npm page fields against the root Cargo.toml (npm checks "repository" for provenance).
test("package.json: repository, homepage, bugs, keywords and version match the root Cargo.toml", () => {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const repo = cargo.match(/^\[package\][\s\S]*?^repository\s*=\s*"([^"]+)"/m);
  assert(repo, "root Cargo.toml repository");
  const repository = repo[1];
  assert.equal(pkg.repository?.url, `git+${repository}.git`, "repository.url must be git+ + Cargo.toml repository + .git");
  assert.equal(pkg.repository?.directory, "wasm/js", "repository.directory");
  assert(typeof pkg.homepage === "string" && pkg.homepage.startsWith(repository), "homepage must start with the Cargo.toml repository");
  assert(typeof pkg.bugs?.url === "string" && pkg.bugs.url.startsWith(repository), "bugs.url must start with the Cargo.toml repository");
  assert(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, "keywords must be a non-empty list");
  const version = cargo.match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m);
  assert(version, "root Cargo.toml version");
  assert.equal(pkg.version, version[1], "version must equal the root Cargo.toml version");
});

test("packed files contain no text 'ricemath-finite-math-rust'", () => {
  const dir = join(installed, "..");
  for (const f of packed.files.map(x => x.path)) {
    const p = join(dir, f);
    if (!existsSync(p)) continue;
    const text = readFileSync(p).toString("latin1");
    assert(!text.includes("ricemath-finite-math-rust"), `file ${f} must not contain ricemath-finite-math-rust`);
  }
});

test("tarball lists the .wasm file and no file outside the files list", () => {
  const paths = packed.files.map(f => f.path).sort();
  assert(paths.includes("finite-math.wasm"), "tarball has finite-math.wasm");
  assert.deepEqual(paths, [...pkg.files, "package.json"].sort());
});

test("load() with no argument and load(bytes) give the recorded fixture result", async () => {
  const { load } = await import(pathToFileURL(installed).href);
  const results = run("cargo", ["run", "--quiet", "-p", "ricemath-finite-math-wasm", "--example", "fixture_results"], root);
  const row = results.split("\n").map(l => l.split("\t"))
    .find(f => f[0] === "R" && f[1] === "f64" && f[2] === "pmt" && f[6] === "0");
  assert(row, "a recorded f64 pmt row with status 0");
  const [, , name, , when, args, , expected] = row;
  const view = new DataView(new ArrayBuffer(8));
  const fromBits = hex => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
  const toBits = v => { view.setFloat64(0, v); return view.getBigUint64(0).toString(16).padStart(16, "0"); };
  for (const m of [await load(), await load(wasmBytes)]) {
    const got = Array.from(m.f64.call(name, args.split(",").map(fromBits), Number(when)), toBits);
    assert.equal(got.join(","), expected, `${name} result bits`);
  }
});
