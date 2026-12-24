import sys
p = sys.argv[1]
src = open(p, encoding='utf8').read()
start = src.index('function checkReleaseWorkflow(yml) {')
end = src.index("test('the setup installs every tool that the gate requires'")
new = r'''function checkReleaseWorkflow(yml) {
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
  assert.equal((publish.match(/if: steps\.exists\.outputs\.found == 'false'/g) ?? []).length, 1);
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

'''
open(p, 'w', encoding='utf8').write(src[:start] + new + src[end:])
