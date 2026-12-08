import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const script = join(dirname(fileURLToPath(import.meta.url)), 'check_runners.sh');

function run(yml) {
  const dir = mkdtempSync(join(tmpdir(), 'runners-'));
  try {
    mkdirSync(join(dir, 'wf'));
    if (yml !== null) writeFileSync(join(dir, 'wf', 'a.yml'), yml);
    return spawnSync('bash', [script, join(dir, 'wf')], { encoding: 'utf8' });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('macos-13 is rejected', () => {
  assert.notEqual(run('runs-on: macos-13\n').status, 0);
});

test('macos-14 is rejected', () => {
  assert.notEqual(run('os: macos-14\n').status, 0);
});

test('macos-15 and macos-15-intel are accepted', () => {
  assert.equal(run('os: macos-15\nos: macos-15-intel\n').status, 0);
});

test('an empty directory is accepted', () => {
  assert.equal(run(null).status, 0);
});
