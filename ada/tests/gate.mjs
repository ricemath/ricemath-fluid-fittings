import assert from 'node:assert/strict';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// Given optional Ada tools, run only the real gate's Ada section with tool stubs.
function runGate(missing = '', failBuild = false, dirtyBuild = false) {
  const root = mkdtempSync(join(tmpdir(), 'ada-gate-'));
  function stub(name, body) {
    const path = join(root, 'bin', name);
    writeFileSync(path, `#!/bin/sh\n${body}\n`);
    chmodSync(path, 0o755);
  }
  try {
    mkdirSync(join(root, 'bin'));
    mkdirSync(join(root, 'tools'));
    mkdirSync(join(root, 'ada'));
    mkdirSync(join(root, 'target/ada/bin'), { recursive: true });
    copyFileSync(resolve('tools/gate.sh'), join(root, 'tools/gate.sh'));
    stub('find', 'if [ -f ada/generated ]; then echo changed; else echo unchanged; fi');
    stub('sort', 'while IFS= read -r line; do printf \"%s\\n\" \"$line\"; done');
    stub('nice', 'shift 2\nexec "$@"');
    for (const tool of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove']) {
      if (tool !== missing) {
        stub(tool, failBuild && tool === 'gprbuild' ? 'exit 77' :
          `${dirtyBuild && tool === 'gprbuild' ? ': > ada/generated\n' : ''}echo '${tool}' "$@"`);
      }
    }
    const runner = join(root, 'target/ada/bin/run_tests');
    writeFileSync(runner, '#!/bin/sh\necho "AUnit stub"\n');
    chmodSync(runner, 0o755);
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh'), '--check-ada'], {
      encoding: 'utf8',
      env: { HOME: root, PATH: join(root, 'bin'), RICEMATH_JS_TOOLS: root },
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('Given no gprbuild, each Ada step skips and the gate ends green', () => {
  const result = runGate('gprbuild');
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED: gprbuild$/gm)?.length, 5);
  assert.match(result.stdout, /GATE GREEN\n$/);
});

for (const tool of ['gnatformat', 'gnatcheck', 'gnatprove']) {
  test(`Given no ${tool}, only that step skips`, () => {
    const result = runGate(tool);
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.match(/^SKIPPED: .*$/gm), [`SKIPPED: ${tool}`]);
    assert.match(result.stdout, /AUnit stub/);
    assert.match(result.stdout, /GATE GREEN\n$/);
  });
}

test('Given all tools, build, lint, silver proof, and AUnit run', () => {
  const result = runGate();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /gnatformat --check/);
  assert.match(result.stdout, /gnatcheck .*gnatcheck.rules/);
  assert.match(result.stdout, /gnatprove .*--level=2 --mode=silver/);
  assert.match(result.stdout, /AUnit stub/);
});

test('Given a compiler failure, the gate fails', () => {
  const result = runGate('', true);
  assert.equal(result.status, 77, result.stderr);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});

// Given a misplaced build artifact, the gate rejects the changed source tree.
test('Given build output under ada, the gate fails', () => {
  const result = runGate('', false, true);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /Ada build changed files under ada/);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});
