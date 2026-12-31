import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const gate = join(repo, 'tools', 'gate.sh');
const TOOLS = 'aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 qemu-aarch64 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc cobc dotnet eslint gnatcheck gnatformat gnatprove gprbuild jar java javac javadoc kotlinc php podchecker prettier pyright swift gofmt git nm pkg-config bash sh sed awk grep head dirname find sort cmp diff cat cp mkdir mktemp chmod touch tee readlink env uname tar tr cut wc tail make'.split(' ');
const TARGETS = 'aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu'.split(' ');

function stub(dir, name, body) {
  const path = join(dir, name);
  writeFileSync(path, body);
  chmodSync(path, 0o755);
}

function runGate(options) {
  const bin = mkdtempSync(join(tmpdir(), 'gate-bin-'));
  try {
    for (const tool of TOOLS) {
      if ([options.missing].flat().includes(tool)) continue;
      let body = '#!/bin/sh\nexit 0\n';
      if (tool === 'cargo') body = '#!/bin/sh\ncase "$1" in fmt|clippy) exit 0;; esac\necho "unexpected cargo invocation" >&2\nexit 73\n';
      if (tool === 'rustup') {
        body = options.rustupFail
          ? '#!/bin/sh\nexit 9\n'
          : `#!/bin/sh\n${(options.targets || TARGETS).map((name) => `echo ${name}`).join('\n')}\n`;
      }
      stub(bin, tool, body);
    }
    return spawnSync('/bin/bash', [gate], {
      env: { HOME: bin, PATH: bin },
      encoding: 'utf8',
      timeout: 20000,
    });
  } finally {
    rmSync(bin, { recursive: true, force: true });
  }
}

function expectEarlyFail(result, message) {
  const text = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
  assert.equal(result.status, 1, text);
  assert.ok(text.includes(message), text);
  assert.equal(text.includes('SKIPPED'), false, text);
  assert.equal(text.includes('GATE GREEN'), false, text);
  assert.equal(text.includes('unexpected cargo invocation'), false, text);
}

for (const tool of TOOLS) {
  test(`missing tool ${tool}`, () => {
    expectEarlyFail(runGate({ missing: tool }), `MISSING TOOL: ${tool}`);
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target}`, () => {
    expectEarlyFail(
      runGate({ targets: TARGETS.filter((name) => name !== target) }),
      `MISSING TOOL: ${target}`,
    );
  });
}

test('rustup cannot list installed targets', () => {
  expectEarlyFail(runGate({ rustupFail: true }), 'cannot list installed Rust targets');
});

test('gate scripts contain no SKIPPED paths', () => {
  const scripts = [gate, join(repo, 'excel/tools/addin.mjs'), ...readdirSync(join(repo, 'tools/gate.d')).filter((name) => name.endsWith('.sh')).map((name) => join(repo, 'tools/gate.d', name)), ...['kotlin', 'php', 'swift', 'vb'].map((name) => join(repo, name, 'gate.sh'))];
  for (const script of scripts) assert.doesNotMatch(readFileSync(script, 'utf8'), /SKIPPED/, script);
});

test('GNATcheck in its dedicated folder is available before command preflight', () => {
  const home = mkdtempSync(join(tmpdir(), 'gate-gnatcheck-'));
  try {
    const bin = join(home, '.local/opt/gnatcheck/gate-bin');
    mkdirSync(bin, { recursive: true });
    stub(bin, 'gnatcheck', '#!/bin/sh\nexit 0\n');
    const src = readFileSync(gate, 'utf8');
    const setup = src.slice(0, src.indexOf('fail()'));
    const helpers = src.slice(src.indexOf('require_tools()'), src.indexOf('require_target()'));
    const result = spawnSync('/bin/bash', ['-c', `${setup}\n${helpers}\nrequire_tool gnatcheck`], {
      env: { HOME: home, PATH: '/nonexistent' }, encoding: 'utf8', timeout: 2000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

test('all missing commands are reported in one preflight', () => {
  const result = runGate({ missing: ['cargo', 'node', 'python3'] });
  for (const name of ['cargo', 'node', 'python3']) expectEarlyFail(result, `MISSING TOOL: ${name}`);
});

test('all missing Rust targets are reported together', () => {
  const result = runGate({ targets: [] });
  for (const target of TARGETS) expectEarlyFail(result, `MISSING TOOL: ${target}`);
});

test('the command preflight succeeds when every command is present', () => {
  const src = readFileSync(gate, 'utf8');
  const helpers = src.slice(src.indexOf('require_tools()'), src.indexOf('require_target()'));
  const result = spawnSync('/bin/bash', ['-c', `${helpers}\nrequire_tool bash`], { encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
});

for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`standalone ${folder} gate fails without ${tool}`, () => {
    const bin = mkdtempSync(join(tmpdir(), 'gate-language-'));
    try {
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      const result = spawnSync('/bin/bash', [join(repo, folder, 'gate.sh')], {
        env: { PATH: bin }, encoding: 'utf8', timeout: 2000,
      });
      expectEarlyFail(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(bin, { recursive: true, force: true });
    }
  });
}

for (const [prefix, tool, program] of [
  ['perl -MTest2::V0 ', 'Test2::V0', 'perl'],
  ["python3 -c 'import pytest'", 'pytest', 'python3'],
  ["Rscript -e 'library(testthat)'", 'R package testthat', 'Rscript'],
  ['cargo fmt --version', 'rustfmt', 'cargo'],
  ['cargo clippy --version', 'clippy', 'cargo'],
]) {
  test(`missing module or component ${tool} fails its probe`, () => {
    const bin = mkdtempSync(join(tmpdir(), 'gate-module-'));
    try {
      stub(bin, program, '#!/bin/sh\nexit 1\n');
      const src = readFileSync(gate, 'utf8');
      const probe = src.split('\n').map((line) => line.trim()).find((line) => line.startsWith(prefix));
      assert.ok(probe, `missing probe: ${prefix}`);
      const result = spawnSync('/bin/bash', ['-c', `set -eu\nfail() { echo "$*" >&2; exit 1; }\nmissing=0\n${probe}\n[ "$missing" -eq 0 ]`], {
        env: { PATH: bin }, encoding: 'utf8', timeout: 2000,
      });
      expectEarlyFail(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(bin, { recursive: true, force: true });
    }
  });
}

test('missing minimum Rust toolchain fails before any build', () => {
  const src = readFileSync(gate, 'utf8');
  const probe = src.split('\n').map((line) => line.trim()).find((line) => line.startsWith('rustup toolchain list |'));
  assert.ok(probe);
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { echo "$*" >&2; exit 1; }\nrustup() { echo stable-x86_64-unknown-linux-gnu; }\nMSRV=0.0.0\nmissing=0\n${probe}\n[ "$missing" -eq 0 ]`], {
    encoding: 'utf8', timeout: 2000,
  });
  expectEarlyFail(result, 'MISSING TOOL: Rust toolchain 0.0.0');
});

test('missing Python examples package fails instead of passing', () => {
  const code = "import importlib.util, runpy, sys; m = runpy.run_path('tools/check_examples_page.py'); importlib.util.find_spec = lambda name: None; sys.exit(m['main']())";
  const result = spawnSync('python3', ['-I', '-c', code], { cwd: repo, encoding: 'utf8', timeout: 2000 });
  expectEarlyFail(result, 'MISSING TOOL: pyrmathfinitemath');
});

function simulatedPreflight(missingModules) {
  const src = readFileSync(gate, 'utf8');
  const helpers = src.slice(src.indexOf('require_tools()'), src.indexOf('# Each uses:'));
  const preflight = src.slice(src.indexOf('require_prerequisites()'), src.indexOf('\nrequire_prerequisites aarch64'));
  const status = missingModules ? 1 : 0;
  const script = `set -euo pipefail
fail() { echo "$*" >&2; exit 1; }
${helpers}
${preflight}
# Simulate installed headers and package directories without depending on the environment.
function [ { case "$1" in -f|-d) return 0;; *) builtin [ "$@";; esac; }
perl() { return ${status}; }
Rscript() { return ${status}; }
python3() { case "$*" in *sysconfig*) echo /include;; *) return ${status};; esac; }
cargo() { return ${status}; }
rustup() { case "$1" in target) printf '%s\\n' ${TARGETS.join(' ')};; toolchain) echo 1.85.0-x86_64-unknown-linux-gnu;; esac; }
sed() { echo 1.85; }
JS_TOOLS=/js-tools
require_prerequisites bash || exit 1
`;
  return spawnSync('/bin/bash', ['-c', script], { encoding: 'utf8', timeout: 2000 });
}

test('preflight succeeds when commands, targets, modules and components are present', () => {
  const result = simulatedPreflight(false);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
});

test('preflight reports every missing module and component together', () => {
  const result = simulatedPreflight(true);
  for (const name of ['Test2::V0', 'pytest', 'R package testthat', 'rustfmt', 'clippy']) {
    expectEarlyFail(result, `MISSING TOOL: ${name}`);
  }
});

test('missing gprbuild fails the Ada build and names the required tool', () => {
  const src = readFileSync(gate, 'utf8');
  const start = src.indexOf('step "Ada: build with warnings as errors (ada/)"');
  const end = src.indexOf('\nstep "Ada: gnatformat --check"', start);
  assert.ok(start >= 0 && end > start, 'Ada build step is missing');
  const step = src.slice(start, end);
  const bin = mkdtempSync(join(tmpdir(), 'gate-no-gprbuild-'));
  try {
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\nfail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }\n${step}`], {
      env: { PATH: bin },
      encoding: 'utf8',
      timeout: 20000,
    });
    const text = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
    assert.notEqual(result.status, 0, text);
    assert.match(text, /gprbuild/);
    assert.match(text, /MISSING TOOL: gprbuild/);
    assert.equal(text.includes('SKIPPED'), false, text);
  } finally {
    rmSync(bin, { recursive: true, force: true });
  }
});

const pinBody = (() => {
  const src = readFileSync(gate, 'utf8');
  const start = src.indexOf('fail()');
  const end = src.indexOf('# end workflow_actions_pinned');
  if (start < 0 || end < 0) throw new Error('workflow pin helper is missing from tools/gate.sh');
  return src.slice(start, end);
})();

function runPin(dir) {
  const root = mkdtempSync(join(tmpdir(), 'gate-pin-'));
  const script = join(root, 'pin.sh');
  writeFileSync(script, `set -euo pipefail\n${pinBody}\nworkflow_actions_pinned "$1"\n`);
  const result = spawnSync('/bin/bash', [script, dir], { encoding: 'utf8', timeout: 20000 });
  rmSync(root, { recursive: true, force: true });
  return result;
}

test('unpinned uses line fails the pin check', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-wf-'));
  try {
    writeFileSync(join(dir, 'ci.yml'), '- uses: actions/checkout@v4\n');
    const result = runPin(dir);
    const text = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
    assert.equal(result.status, 1, text);
    assert.match(text, /unpinned workflow action/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('pinned uses line passes the pin check', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-wf-'));
  try {
    writeFileSync(
      join(dir, 'ci.yml'),
      '- uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n',
    );
    const result = runPin(dir);
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('a workflow directory with no yml passes the pin check', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-wf-'));
  try {
    const result = runPin(dir);
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('release-ci pins every action and runs setup, the prerequisite test, and the gate', () => {
  const yml = readFileSync(join(repo, '.github/workflows/release-ci.yml'), 'utf8');
  const gateJob = yml.split(/^ {2}\S/m)[1] ? yml.slice(yml.indexOf('\n  gate:'), yml.indexOf('\n  native:')) : yml;
  assert.match(gateJob, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(gateJob, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(gateJob, /nice -n 10 tools\/gate\.sh/);
  assert.equal(gateJob.includes('tee '), false);
  const uses = yml.split('\n').filter((line) => line.includes('uses:'));
  assert.ok(uses.length >= 6);
  for (const line of uses) assert.match(line, /@[0-9a-f]{40} # \S/);
  const result = runPin(join(repo, '.github/workflows'));
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
});

test('release-ci tests the unpacked package in the native, Alpine and emulated jobs', () => {
  const yml = readFileSync(join(repo, '.github/workflows/release-ci.yml'), 'utf8');
  const start = (name) => yml.indexOf(`\n  ${name}:`);
  const jobs = {
    native: yml.slice(start('native'), start('musl')),
    musl: yml.slice(start('musl'), start('emulated')),
    emulated: yml.slice(start('emulated')),
  };
  for (const [name, job] of Object.entries(jobs)) {
    assert.match(job, /cargo package --no-verify --allow-dirty --locked/, name);
    assert.match(job, /tar -xzf/, name);
    assert.match(job, /\.crate/, name);
  }
  for (const name of ['native', 'musl']) {
    assert.match(jobs[name], /expected exactly one \.crate file/, name);
  }
  assert.match(jobs.native, /cygpath -u/);
  assert.match(jobs.native, /RUNNER_OS" = Windows/);
  assert.match(jobs.emulated, /CROSS_CONFIG=.*cross\.toml.*cross test --release --target/);
});

function runRelease(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  try {
    writeFileSync(join(root, 'CITATION.cff'), citation);
    writeFileSync(join(root, '.zenodo.json'), zenodo);
    const src = readFileSync(gate, 'utf8');
    const start = src.indexOf('step "release files: CITATION.cff and .zenodo.json"');
    assert.ok(start >= 0, 'release-file gate step is missing');
    const end = src.indexOf('\nstep ', start + 1);
    assert.ok(end > start, 'release-file gate step has no following step');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${src.slice(start, end)}`], {
      cwd: root,
      encoding: 'utf8',
      timeout: 20000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('release metadata passes with empty owner fields', () => {
  const result = runRelease(readFileSync(join(repo, 'CITATION.cff'), 'utf8'), readFileSync(join(repo, '.zenodo.json'), 'utf8'));
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
});

test('a filled CITATION.cff doi fails the release step', () => {
  const result = runRelease(`${readFileSync(join(repo, 'CITATION.cff'), 'utf8')}doi: "filled"\n`, readFileSync(join(repo, '.zenodo.json'), 'utf8'));
  assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stderr, /CITATION.cff.*doi/);
});

test('a filled Zenodo doi fails the release step', () => {
  const zenodo = JSON.parse(readFileSync(join(repo, '.zenodo.json'), 'utf8'));
  zenodo.doi = 'filled';
  const result = runRelease(readFileSync(join(repo, 'CITATION.cff'), 'utf8'), JSON.stringify(zenodo));
  assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stderr, /zenodo.*doi/);
});

test('ci runs the gate on push and pull request with pinned actions', () => {
  const yml = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(yml, /^name: gate$/m);
  assert.match(yml, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
  assert.match(yml, /permissions:\n  contents: read/);
  assert.match(yml, /runs-on: ubuntu-24.04/);
  const commands = ['bash .github/workflows/gate-setup.sh', 'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh'];
  let previous = -1;
  for (const command of commands) {
    const position = yml.indexOf(command);
    assert.ok(position > previous, command);
    previous = position;
  }
  const uses = yml.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(uses.length, 1);
  for (const line of uses) assert.match(line, /@[0-9a-f]{40} # \S/);
});

test('ci job uses the shared gate image by its sha256 digest', () => {
  const yml = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(yml, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.equal(yml.includes('ghcr.io/ricemath/ricemath-gate:'), false);
});

test('ci checkout has fetch-depth 0', () => {
  const yml = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(yml, /uses: actions\/checkout@[0-9a-f]{40} # \S+\n\s+with:\n\s+fetch-depth: 0\n/);
});

test('ci sets safe.directory for the workspace', () => {
  const yml = readFileSync(join(repo, '.github/workflows/ci.yml'), 'utf8');
  assert.match(yml, /git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
});

test('gate-setup.sh installs no tool', () => {
  const setup = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');
  const installers = /apt-get|apt install|rustup (target|toolchain|component)|npm install|pip install|cpanm|go install|brew|snap|curl |wget |sudo /;
  for (const line of setup.split('\n')) {
    if (line.trimStart().startsWith('#')) continue;
    assert.equal(installers.test(line), false, line);
  }
  assert.match(setup, /cargo fetch --locked --manifest-path/);
});

for (const field of ['orcid', 'date-released']) {
  test(`a filled CITATION.cff ${field} fails the release step`, () => {
    const citation = `${readFileSync(join(repo, 'CITATION.cff'), 'utf8')}  ${field}: "filled"\n`;
    const result = runRelease(citation, readFileSync(join(repo, '.zenodo.json'), 'utf8'));
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`CITATION.cff ${field}`), result.stderr);
  });
}

for (const field of ['publication_date', 'orcid', 'title', 'license']) {
  test(`an invalid Zenodo ${field} fails the release step`, () => {
    const zenodo = JSON.parse(readFileSync(join(repo, '.zenodo.json'), 'utf8'));
    if (field === 'orcid') zenodo.creators[0].orcid = 'filled';
    else zenodo[field] = 'filled';
    const result = runRelease(readFileSync(join(repo, 'CITATION.cff'), 'utf8'), JSON.stringify(zenodo));
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(field), result.stderr);
  });
}

test('explicitly empty citation owner fields pass the release step', () => {
  const citation = `${readFileSync(join(repo, 'CITATION.cff'), 'utf8')}orcid: ""\ndoi: ""\ndate-released: ""\n`;
  const result = runRelease(citation, readFileSync(join(repo, '.zenodo.json'), 'utf8'));
  assert.equal(result.status, 0, result.stderr);
});

function runPackage(list, exitCode = 0) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    writeFileSync(join(root, 'list.txt'), list.join('\n') + '\n');
    stub(bin, 'cargo', `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${exitCode}\n`);
    const src = readFileSync(gate, 'utf8');
    const start = src.indexOf('step "crates.io package: file list and size"');
    assert.ok(start >= 0, 'crates.io package gate step is missing');
    const end = src.indexOf('\nstep ', start + 1);
    assert.ok(end > start, 'crates.io package gate step has no following step');
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nstep() { :; }\n${src.slice(start, end)}`], {
      cwd: repo,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      encoding: 'utf8',
      timeout: 20000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const packageList = (() => {
  const src = readFileSync(gate, 'utf8');
  const extra = [...src.matchAll(/^EXTRA = \(([^)]*)\)/gm)][0][1].match(/"[^"]+"/g) ?? [];
  const top = ['Cargo.toml', 'Cargo.toml.orig', 'Cargo.lock', '.cargo_vcs_info.json', 'README.md', 'LICENSE-MIT',
    'LICENSE-APACHE', 'NOTICE', 'PROVENANCE.md', 'CHANGELOG.md', 'CITATION.cff'];
  const tree = ['src', 'tests', 'examples'].flatMap((dir) =>
    readdirSync(join(repo, dir), { recursive: true }).map((name) => `${dir}/${name}`))
    .filter((path) => statSync(join(repo, path)).isFile());
  return [...top, ...extra.map((name) => JSON.parse(name)), ...tree];
})();

test('the package list of this repository passes the crates.io step', () => {
  const result = runPackage(packageList);
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, /crates\.io package: \d+ files, archive \d+ bytes/);
});

test('an extra path fails the crates.io step and is named', () => {
  const result = runPackage([...packageList, 'tools/gate.sh']);
  assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
  assert.ok(result.stderr.includes('tools/gate.sh'), result.stderr);
});

test('a package list without LICENSE-MIT fails the crates.io step', () => {
  const result = runPackage(packageList.filter((path) => path !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
  assert.ok(result.stderr.includes('LICENSE-MIT'), result.stderr);
});

test('a failing cargo fails the crates.io step', () => {
  const result = runPackage(packageList, 1);
  assert.equal(result.status, 1, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(yml) {
  assert.match(yml, /^name: release$/m);
  assert.match(yml, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.equal(yml.includes('pull_request'), false);
  assert.equal(yml.includes('secrets.'), false);
  const check = yml.slice(yml.indexOf('\n  check:'), yml.indexOf('\n  publish-crate:'));
  const publish = yml.slice(yml.indexOf('\n  publish-crate:'));
  assert.ok(check.length > 0 && publish.length > 0);
  assert.equal(check.includes('id-token'), false);
  assert.equal(check.includes('environment:'), false);
  assert.equal(check.includes('tools/gate.sh'), false);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /permissions:\n      contents: read\n      id-token: write\n/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /id: auth\n/);
  assert.match(publish, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  assert.equal((publish.match(/if: steps\.exists\.outputs\.found == 'false'/g) ?? []).length, 3);
  assert.equal((publish.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  const uses = yml.split('\n').filter((line) => line.includes('uses:'));
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /@[0-9a-f]{40} # \S/);
}

test('release workflow publishes by tag with trusted publishing and no stored token', () => {
  checkReleaseWorkflow(readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8'));
});

test('release workflow check fails when id-token is in the check job, a secret is used, or the environment is removed', () => {
  const yml = readFileSync(join(repo, '.github/workflows/release.yml'), 'utf8');
  const check = yml.replace('    runs-on: ubuntu-24.04\n    steps:\n', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:\n');
  assert.notEqual(check, yml);
  assert.throws(() => checkReleaseWorkflow(check));
  const secret = yml.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(secret, yml);
  assert.throws(() => checkReleaseWorkflow(secret));
  const env = yml.replace('    environment: crates-io\n', '');
  assert.notEqual(env, yml);
  assert.throws(() => checkReleaseWorkflow(env));
});

test('the gate still fails when each required tool is missing (setup installs nothing)', () => {
  const setup = readFileSync(join(repo, '.github/workflows/gate-setup.sh'), 'utf8');
  const line = readFileSync(gate, 'utf8').split('\n').find((l) => l.startsWith('require_prerequisites '));
  const tools = line.replace(/^require_prerequisites /, '').replace(/ \|\| exit 1$/, '').split(' ');
  assert.deepEqual([...tools].sort(), [...TOOLS].sort());
  assert.equal(/Perl::Tidy|cpanm|npm install|pip install/.test(setup), false);
});
