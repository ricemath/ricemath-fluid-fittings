import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

function fromJar(main) {
  const env = { ...process.env };
  for (const key of ['RICEMATH_FLUID_FITTINGS_LIB', 'JAVA_TOOL_OPTIONS', 'JDK_JAVA_OPTIONS',
    '_JAVA_OPTIONS', 'LD_LIBRARY_PATH', 'DYLD_LIBRARY_PATH']) {
    delete env[key];
  }
  const result = spawnSync('java', ['--enable-native-access=ALL-UNNAMED', '-Djava.library.path=',
    '-cp', 'target/java/fluid-fittings.jar:target/java/test', main], {
    env, encoding: 'utf8', timeout: 30000,
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  return result.stdout;
}

// Given the gate jar, when replayed without native overrides, then all fixture rows pass.
test('jar replays fixtures without a library property or library path', { timeout: 35000 }, () => {
  assert.match(fromJar('ReplayTest'), /ReplayTest: ok \(\d+ f64 rows, \d+ f32 rows\)/);
});

// Given the jar and POM, when the loader and metadata checks run, then diagnostics and cleanup pass.
test('jar diagnoses missing platforms, cleans extraction, and supplies Central metadata', { timeout: 35000 }, () => {
  const output = fromJar('JarTest');
  assert.match(output, /POM metadata and Cargo version PASS/);
  assert.match(output, /bundled load, private extraction, cleanup, missing platform PASS/);
});
