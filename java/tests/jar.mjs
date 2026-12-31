import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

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

const gate = resolve("tools/gate.sh");

// Given binary archive output, when the standalone Go gate runs, then extraction uses a regular file.
test("standalone Go check extracts a complete archive file", () => {
  const script = readFileSync(gate, "utf8");
  const start = script.indexOf('go_alone=$(mktemp -d)');
  const end = script.indexOf('\n(\n', start);
  const prepare = script.slice(start, end);
  assert.doesNotMatch(prepare, /\|\s*tar/);
  const root = mkdtempSync(join(tmpdir(), "gate-go-archive-"));
  const result = spawnSync("/bin/bash", ["-euo", "pipefail", "-c",
    `${prepare}\ntest -f "$go_alone/go/go.mod"\ntest -f "$go_alone/go/README.md"`], {
    env: { ...process.env, TMPDIR: root }, encoding: "utf8", timeout: 10000,
  });
  assert.equal(result.status, 0, result.stderr);
});

// Given the Maven workflow, when read, then only a v tag publishes after every native replay.
test("Maven publishes only v tags after all native platforms replay the combined jar", () => {
  const workflow = readFileSync(".github/workflows/maven.yml", "utf8");
  const cRelease = readFileSync(".github/workflows/c-release.yml", "utf8");
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.slice(workflow.indexOf("\n  publish:"));
  assert.match(publish, /needs: replay/);
  assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref_name, 'v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /os\.memfd_create\('maven-settings'\)/);
  assert.match(publish, /pass_fds=\(descriptor,\), check=True/);
  assert.doesNotMatch(publish, /--settings <\(/);
  assert.match(publish, /os.environ\['TAG'\] == 'v' \+ version/);
  assert.match(publish, /Version already on Maven Central; nothing to publish/);
  assert.match(publish, /if error.code != 404:/);
  assert.match(publish, /maven-central secret \$name is not set/);
  assert.match(publish, /if: steps.central.outputs.publish == 'true'[\s\S]*?Sign and publish/);
  const native = workflow.slice(workflow.indexOf("\n  native:"), workflow.indexOf("\n  package:"));
  const targets = (text) => [...text.matchAll(/- target: (\S+)/g)].map((m) => m[1]);
  // The Java jar uses the 5 normal targets; c-release also has Windows ARM64 and level builds.
  assert.deepEqual(targets(native), targets(cRelease).slice(0, 5));
  const runners = (text) => [...text.matchAll(/-? ?os: (\S+)/g)].map((m) => m[1]);
  assert.deepEqual(runners(native), runners(cRelease.slice(0, cRelease.indexOf("\n  release:"))).slice(0, 5));
  const replay = workflow.slice(workflow.indexOf("\n  replay:"), workflow.indexOf("\n  publish:"));
  assert.deepEqual(runners(replay), runners(native));
  assert.match(replay, /name: java-jars/);
  assert.match(replay, /-Djava.library.path=/);
  assert.match(replay, /CoverageTest ReplayTest ErrorTest ThreadTest JarTest/);
  assert.match(workflow, /merge-multiple: true/);
  for (const line of workflow.split("\n").filter((l) => /^\s*-?\s*uses:/.test(l))) {
    assert.match(line, /uses: (actions\/(checkout|upload-artifact|download-artifact|setup-java)|dtolnay\/rust-toolchain)@[a-f0-9]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
});
