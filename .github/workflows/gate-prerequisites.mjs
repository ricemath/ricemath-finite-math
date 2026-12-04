import { test } from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const gate = join(repo, 'tools', 'gate.sh');
const TOOLS = 'aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 qemu-aarch64 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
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
      if (tool === options.missing) continue;
      let body = '#!/bin/sh\nexit 0\n';
      if (tool === 'cargo') body = '#!/bin/sh\necho "unexpected cargo invocation" >&2\nexit 73\n';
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
    expectEarlyFail(runGate({ missing: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target}`, () => {
    expectEarlyFail(
      runGate({ targets: TARGETS.filter((name) => name !== target) }),
      `required Rust target ${target} is not installed`,
    );
  });
}

test('rustup cannot list installed targets', () => {
  expectEarlyFail(runGate({ rustupFail: true }), 'cannot list installed Rust targets');
});

test('SKIPPED lines name a repository file, not a missing tool', () => {
  const skipped = readFileSync(gate, 'utf8').split('\n').filter((line) => line.includes('SKIPPED'));
  assert.ok(skipped.length > 0);
  for (const line of skipped) {
    assert.match(line, /no C files|no JavaScript files|excel\/manifest\.xml|excel\/tools\/addin\.mjs/);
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
