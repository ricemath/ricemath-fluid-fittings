// Regression tests of the gate prerequisite block and the workflow pin step.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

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
const TOOLS = [
  "aarch64-linux-gnu-gcc", "qemu-aarch64", "c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go", "gofumpt", "goimports",
  "golangci-lint", "java", "javac", "javadoc", "jar", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "node", "octave", "perl",
  "perlcritic", "perltidy", "podchecker", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck",
  "tsc", "wine", "x86_64-w64-mingw32-gcc", "gfortran", "fpm",
];
const TARGETS = ["aarch64-unknown-linux-gnu", "thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

// Given CI setup, when prerequisites are installed, then a JDK supporting release 22 is included.
test("CI setup installs a JDK supporting Java 22", () => {
  const setup = readFileSync(".github/workflows/gate-setup.sh", "utf8");
  const versions = [...setup.matchAll(/\bopenjdk-(\d+)-jdk-headless\b/g)];
  assert.ok(versions.some((match) => Number(match[1]) >= 22));
});

function stub(bin, name, body) {
  const path = join(bin, name);
  writeFileSync(path, `#!/bin/sh\n${body}\n`);
  chmodSync(path, 0o755);
}

// Runs the gate over a bin folder of stubs. `missing` is a tool left out,
// `targets` the list rustup prints (null: rustup fails), `badModule` a Perl module that fails.
function runGate({ missing = "", targets = TARGETS, badModule = "", noPytest = false, noTestthat = false, localPerl = false } = {}) {
  const home = mkdtempSync(join(tmpdir(), "gate-home-"));
  const bin = join(home, "bin");
  mkdirSync(bin);
  for (const tool of TOOLS) {
    if (tool === missing) continue;
    if (tool === "cargo") {
      stub(bin, tool, 'case "$1" in fmt|clippy) [ "$2" = --version ] && exit 0;; esac\necho unexpected cargo invocation\nexit 73');
    } else if (tool === "rustup") {
      stub(bin, tool, targets === null ? "exit 9" : `printf '%s\\n' ${targets.join(" ")}`);
    } else if (tool === "perl") {
      stub(bin, tool, localPerl ? '[ "$PERL5LIB" = "$HOME/perl5/lib/perl5" ]' : badModule ? `case "$*" in *${badModule}*) exit 2;; esac\nexit 0` : "exit 0");
    } else if (tool === "python3") {
      stub(bin, tool, noPytest ? 'case "$*" in *pytest*) exit 1;; esac\nexit 0' : "exit 0");
    } else if (tool === "Rscript") {
      stub(bin, tool, noTestthat ? 'case "$*" in *testthat*) exit 1;; esac\nexit 0' : "exit 0");
    } else {
      stub(bin, tool, "exit 0");
    }
  }
  const r = spawnSync("/bin/bash", [gate], {
    env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: join(home, "js") },
    encoding: "utf8",
  });
  return { status: r.status, out: `${r.stdout}${r.stderr}`, err: r.stderr };
}

function assertRefused(r, message) {
  assert.equal(r.status, 1);
  assert.ok(r.err.includes(`gate: ERROR: ${message}`), r.err);
  assert.ok(!r.out.includes("SKIPPED"));
  assert.ok(!r.out.includes("GATE GREEN"));
  assert.ok(!r.out.includes("unexpected cargo invocation"));
}

for (const tool of TOOLS) {
  test(`gate stops when ${tool} is missing`, () => {
    assertRefused(runGate({ missing: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of TARGETS) {
  test(`gate stops when Rust target ${target} is missing`, () => {
    const rest = TARGETS.filter((t) => t !== target);
    assertRefused(runGate({ targets: rest }), `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test("gate stops when rustup fails", () => {
  assertRefused(runGate({ targets: null }), "cannot list installed Rust targets");
});
for (const mod of ["FFI::Platypus", "Test2::V0"]) {
  test(`gate stops when Perl module ${mod} is missing`, () => {
    assertRefused(runGate({ badModule: mod }), `required Perl module ${mod} is missing`);
  });
}
test("gate stops when pytest is missing", () => {
  assertRefused(runGate({ noPytest: true }), "required Python module pytest is missing");
});
test("gate stops when testthat is missing", () => {
  assertRefused(runGate({ noTestthat: true }), "required R package testthat is missing");
});
test("gate includes local Perl modules before checking prerequisites", () => {
  const result = runGate({ localPerl: true });
  assert.equal(result.status, 73);
  assert.match(result.out, /unexpected cargo invocation/);
  assert.doesNotMatch(result.out, /required Perl module/);
});

function pins(line) {
  const dir = mkdtempSync(join(tmpdir(), "gate-wf-"));
  writeFileSync(join(dir, "ci.yml"), `jobs:\n  a:\n    steps:\n      - ${line}\n`);
  return spawnSync("/bin/bash", [gate, "--check-pins", dir], { encoding: "utf8" });
}

test("an unpinned uses line fails the pin check", () => {
  assert.equal(pins("uses: actions/checkout@v4").status, 1);
});
test("a pinned uses line passes the pin check", () => {
  const sha = "0123456789abcdef0123456789abcdef01234567";
  assert.equal(pins(`uses: actions/checkout@${sha} # v4`).status, 0);
});
test("a folder with no workflow passes the pin check", () => {
  const dir = mkdtempSync(join(tmpdir(), "gate-wf-"));
  assert.equal(spawnSync("/bin/bash", [gate, "--check-pins", dir]).status, 0);
});

function runners(line) {
  const dir = mkdtempSync(join(tmpdir(), "gate-wf-"));
  writeFileSync(join(dir, "x.yml"), `jobs:\n  a:\n    ${line}\n`);
  return spawnSync("/bin/bash", [gate, "--check-runners", dir], { encoding: "utf8" });
}
test("a job on macos-13 fails the runner check", () => {
  assert.equal(runners("runs-on: macos-13").status, 1);
});
test("a job on macos-14 fails the runner check", () => {
  assert.equal(runners("runs-on: macos-14").status, 1);
});
test("jobs on macos-15, macos-15-intel and macos-latest pass the runner check", () => {
  for (const os of ["macos-15", "macos-15-intel", "macos-latest"]) {
    assert.equal(runners(`runs-on: ${os}`).status, 0, os);
  }
});
test("the real workflows pass the runner check", () => {
  assert.equal(spawnSync("/bin/bash", [gate, "--check-runners", resolve(".github/workflows")]).status, 0);
});

// Given release metadata copies, when the gate checks them, then owner fields stay blank.
function releaseFiles({ citation, zenodo } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "gate-release-"));
  writeFileSync(join(dir, "CITATION.cff"), citation ?? readFileSync("CITATION.cff", "utf8"));
  writeFileSync(join(dir, ".zenodo.json"), zenodo ?? readFileSync(".zenodo.json", "utf8"));
  return spawnSync("/bin/bash", [gate, "--check-release-files", dir], { encoding: "utf8" });
}

test("real release files pass with blank owner fields", () => {
  const result = releaseFiles();
  assert.equal(result.status, 0, result.stderr);
});
test("a filled DOI in CITATION.cff fails the release step", () => {
  const citation = `${readFileSync("CITATION.cff", "utf8")}doi: "filled"\n`;
  assert.equal(releaseFiles({ citation }).status, 1);
});
test("a filled DOI in .zenodo.json fails the release step", () => {
  const metadata = JSON.parse(readFileSync(".zenodo.json", "utf8"));
  metadata.doi = "filled";
  assert.equal(releaseFiles({ zenodo: JSON.stringify(metadata) }).status, 1);
});

// Given the CI workflow, when inspected, then both events run setup, tests and the gate.
test("CI runs the gate on push and pull request with pinned actions", () => {
  const workflow = readFileSync(".github/workflows/ci.yml", "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay/);
  const commands = [
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ];
  let position = -1;
  for (const command of commands) {
    const next = workflow.indexOf(`run: ${command}`);
    assert.ok(next > position, command);
    position = next;
  }
  assert.equal((workflow.match(/uses:/g) ?? []).length, 3);
  const result = spawnSync("/bin/bash", [gate, "--check-pins", resolve(".github/workflows")], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
});

// Given malformed or changed metadata, when checked, then each release invariant is enforced.
for (const [name, mutate] of [
  ["title mismatch", (data) => { data.title = "other"; }],
  ["license mismatch", (data) => { data.license = "MIT"; }],
  ["publication date", (data) => { data.publication_date = "filled"; }],
  ["creator ORCID", (data) => { data.creators[0].orcid = "filled"; }],
  ["missing creator ORCID", (data) => { delete data.creators[0].orcid; }],
  ["second creator ORCID", (data) => { data.creators.push({ name: "Other", orcid: "filled" }); }],
  ["missing creators", (data) => { delete data.creators; }],
  ["empty creators", (data) => { data.creators = []; }],
]) {
  test(`release step rejects Zenodo ${name}`, () => {
    const data = JSON.parse(readFileSync(".zenodo.json", "utf8"));
    mutate(data);
    assert.equal(releaseFiles({ zenodo: JSON.stringify(data) }).status, 1);
  });
}
for (const field of ["orcid", "doi", "date-released"]) {
  test(`release step rejects filled CFF ${field} and accepts an empty string`, () => {
    const citation = readFileSync("CITATION.cff", "utf8");
    assert.equal(releaseFiles({ citation: `${citation}  ${field}: "filled"\n` }).status, 1);
    assert.equal(releaseFiles({ citation: `${citation}  ${field}: ""\n` }).status, 0);
  });
}
for (const [name, before, after] of [
  ["version", "cff-version: 1.2.0", "cff-version: 1.1.0"],
  ["title", 'title: "ricemath-fluid-fittings"', 'title: ""'],
  ["license", 'license: "MIT OR Apache-2.0"', 'license: "MIT"'],
]) {
  test(`release step rejects invalid CFF ${name}`, () => {
    const citation = readFileSync("CITATION.cff", "utf8").replace(before, after);
    assert.equal(releaseFiles({ citation }).status, 1);
  });
}
test("release step rejects malformed JSON", () => {
  assert.equal(releaseFiles({ zenodo: "{" }).status, 1);
});

// Given a stub cargo that prints a file list, when the crates.io package step runs, then it
// accepts only allowed paths with the required files.
function cratePackage({ list, exit = 0 }) {
  const bin = mkdtempSync(join(tmpdir(), "gate-crate-bin-"));
  const listFile = join(bin, "list.txt");
  writeFileSync(listFile, list.join("\n"));
  stub(bin, "cargo", `cat '${listFile}'\nexit ${exit}`);
  return spawnSync("/bin/bash", [gate, "--check-crate-package", resolve(".")], {
    env: { ...process.env, HOME: bin, PATH: `${bin}:${process.env.PATH}` },
    encoding: "utf8",
  });
}
const realList = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], { encoding: "utf8" });
const repoList = (realList.stdout ?? "").split("\n").filter(Boolean);

test("crates.io package step passes with the list of this repository", () => {
  assert.equal(realList.status, 0, realList.stderr);
  const result = cratePackage({ list: repoList });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test("crates.io package step names an extra path", () => {
  const result = cratePackage({ list: [...repoList, "tools/check_specs.py"] });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /path is not allowed: tools\/check_specs\.py/);
});
test("crates.io package step rejects a list without LICENSE-MIT", () => {
  const result = cratePackage({ list: repoList.filter((p) => p !== "LICENSE-MIT") });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required file is missing: LICENSE-MIT/);
});
test("crates.io package step fails when cargo fails", () => {
  const result = cratePackage({ list: repoList, exit: 1 });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /cargo package --list failed/);
});

// Given the release workflow, when checked, then only the publish step uses the organization secret.
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\npermissions:\n  contents: read\njobs:$/m);
  assert.doesNotMatch(workflow, /pull_request|workflow_dispatch|schedule/);
  assert.doesNotMatch(workflow, /id-token|crates-io-auth-action/);
  assert.equal((workflow.match(/secrets\./g) ?? []).length, 1);
  const publish = workflow.match(/^  publish-crate:\n(?:(?!^  \S)[\s\S])*/m)?.[0] ?? "";
  const check = workflow.slice(workflow.indexOf("\n  check:"), workflow.indexOf("\n  publish-crate:"));
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read$/m);
  assert.match(check, /run: nice -n 10 tools\/gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /run: cargo publish --dry-run --locked/);
  assert.match(publish, /^        id: exists$/m);
  assert.match(publish, /https:\/\/index\.crates\.io\/ri\/ce\/ricemath-fluid-fittings/);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => /^        run: cargo publish --locked$/m.test(step));
  assert.equal(publishSteps.length, 1);
  assert.match(publishSteps[0], /^if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publishSteps[0], /        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}\n?$/);
  for (const line of workflow.split("\n").filter((l) => /^\s*-?\s*uses:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # v\d/, line);
  }
}

test("release workflow publishes from a v tag with the organization token only", () => {
  checkReleaseWorkflow(readFileSync(".github/workflows/release.yml", "utf8"));
});

// Given a misplaced token, when checked, then job and second-step secret use both fail.
for (const location of ["job", "second step"]) {
  test(`release workflow rejects a token at ${location} level`, () => {
    const workflow = readFileSync(".github/workflows/release.yml", "utf8");
    const token = "          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
    const misplaced = location === "job"
      ? "    env:\n" + token.slice(4)
      : "      - run: echo misplaced\n        env:\n" + token;
    const changed = workflow.replace("        env:\n" + token, "")
      .replace("  publish-crate:\n", "  publish-crate:\n" + (location === "job" ? misplaced : ""));
    const invalid = location === "job" ? changed : changed + misplaced;
    assert.notEqual(invalid, workflow);
    assert.throws(() => checkReleaseWorkflow(invalid), { name: "AssertionError" });
  });
}

// Given the setup, when its commands run with stubs, then every gate input is prepared.
function setupCommands(source = readFileSync('.github/workflows/gate-setup.sh', 'utf8'), locks = null) {
  const bin = mkdtempSync(join(tmpdir(), 'gate-setup-bin-'));
  for (const name of ['sudo', 'npm', 'python3', 'go', 'rustup', 'cargo']) {
    stub(bin, name, `printf '%s' '${name}'; printf ' <%s>' "$@"; printf '\\n'`);
  }
  if (locks === null) {
    const listed = spawnSync('git', ['ls-files', 'Cargo.lock', '*/Cargo.lock'], { encoding: 'utf8' });
    assert.equal(listed.status, 0, listed.stderr);
    locks = listed.stdout.trim().split('\n');
  }
  stub(bin, 'git', `printf '%s\\n' ${locks.map((lock) => `'${lock}'`).join(' ')}`);
  // The setup normally changes to the repository relative to its own path.
  const script = source.replace(/^cd .*$/m, '');
  const result = spawnSync('/bin/bash', ['-c', script], {
    env: { ...process.env, HOME: bin, PATH: `${bin}:${process.env.PATH}` },
    encoding: 'utf8',
    timeout: 5000,
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

const providers = {
  'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', 'qemu-aarch64': 'qemu-user',
  'c++': 'build-essential', cc: 'build-essential', 'g++': 'build-essential', gcc: 'build-essential',
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
  mkoctfile: 'octave-dev', octave: 'octave', wine: 'wine',
  perlcritic: 'libperl-critic-perl', perltidy: 'perltidy',
  R: 'r-base-dev', Rscript: 'r-base-dev',
  gfortran: 'gfortran', fpm: 'fortran-fpm',
  jar: 'openjdk-25-jdk-headless', java: 'openjdk-25-jdk-headless', javac: 'openjdk-25-jdk-headless', javadoc: 'openjdk-25-jdk-headless',
  mh_lint: 'miss_hit', mh_metric: 'miss_hit', mh_style: 'miss_hit',
  gofumpt: 'mvdan.cc/gofumpt', goimports: 'golang.org/x/tools/cmd/goimports',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck',
  'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint',
  tsc: 'typescript', eslint: 'eslint', prettier: 'prettier', ruff: 'ruff', maturin: 'maturin',
};
const runnerTools = new Set(['bash', 'git', 'perl', 'podchecker', 'prove', 'python3', 'rustup']);
const gateSource = readFileSync(gate, 'utf8');
const requiredTools = new Set([
  ...TOOLS,
  ...[...gateSource.matchAll(/(?:require_tool|command -v) ([\w+-]+)/g)].map((m) => m[1]),
  ...[...gateSource.matchAll(/for tool in ([^;\n]+); do/g)].flatMap((m) => m[1].split(' ')),
]);

function checkSetupTool(commands, tool) {
  if (runnerTools.has(tool)) return;
  if (['cargo', 'node', 'go'].includes(tool)) {
    for (const file of ['ci.yml', 'release.yml']) {
      const workflow = readFileSync(`.github/workflows/${file}`, 'utf8');
      const requirement = tool === 'cargo' ? /RUSTUP_TOOLCHAIN: 1\.100\.1/ :
        tool === 'node' ? /node-version: ['"]?22\.22\.1['"]?/ : /go-version: ['"]1\.26\.11['"]/;
      assert.match(workflow, requirement, `${file}: missing pinned ${tool}`);
    }
    return;
  }
  const provider = providers[tool];
  assert.ok(provider, `no setup provider for gate tool ${tool}`);
  assert.ok(commands.includes(`<${provider}>`) || commands.includes(`<${provider}@`) ||
    commands.includes(`<${provider}==`), `setup does not install ${tool} (${provider})`);
}

test('setup covers each gate tool with an install or a runner tool', () => {
  const commands = setupCommands();
  for (const tool of requiredTools) checkSetupTool(commands, tool);
});

// Given a removed install, when coverage runs, then it fails and names the tool.
for (const [tool, provider] of Object.entries(providers)) {
  test(`setup coverage names removed ${tool}`, () => {
    const source = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
    const changed = source.replaceAll(provider, 'removed-provider');
    assert.throws(() => checkSetupTool(setupCommands(changed), tool), (error) => error.message.includes(tool));
  });
}

test('setup installs the Python wheel builder and venv support', () => {
  const commands = setupCommands();
  assert.ok(commands.includes('<maturin==1.16.0>'), 'missing pinned maturin');
  assert.ok(commands.includes('<python3-venv>'), 'missing python3-venv');
  for (const module of ['pytest', 'ruff', 'miss_hit']) {
    assert.match(commands, new RegExp(`<${module}==\\d+\\.\\d+\\.\\d+>`), module);
  }
  for (const module of ['libffi-platypus-perl', 'libtest2-suite-perl']) {
    assert.ok(commands.includes(`<${module}>`), module);
  }
  for (const pkg of ['@types/node', 'typescript', 'eslint', 'typescript-eslint', 'prettier']) {
    assert.ok(commands.includes(`<${pkg}@`), pkg);
  }
});

test('setup installs each gate Rust target', () => {
  const commands = setupCommands();
  const targets = gateSource.match(/for target in ([^;]+); do/)[1].split(' ');
  for (const target of targets) assert.ok(commands.includes(`<${target}>`), target);
});

test('setup fetches every tracked Cargo.lock with its manifest and --locked', () => {
  const locks = spawnSync('git', ['ls-files', 'Cargo.lock', '*/Cargo.lock'], { encoding: 'utf8' });
  assert.equal(locks.status, 0, locks.stderr);
  const commands = setupCommands();
  for (const lock of locks.stdout.trim().split('\n')) {
    const manifest = lock.replace(/Cargo.lock$/, 'Cargo.toml');
    assert.ok(commands.includes(`cargo <fetch> <--locked> <--manifest-path> <${manifest}>`), `${manifest}: ${commands}`);
  }
});

test('setup also fetches a new independent lockfile without a setup edit', () => {
  const commands = setupCommands(undefined, ['Cargo.lock', 'python/pyo3/Cargo.lock', 'extra/Cargo.lock']);
  assert.ok(commands.includes('cargo <fetch> <--locked> <--manifest-path> <extra/Cargo.toml>'));
});

// Given apt setup, when inspected, then it updates and omits recommended packages.
test('setup installs apt packages without recommendations', () => {
  const commands = setupCommands().split('\n');
  const update = commands.findIndex((line) => line === 'sudo <apt-get> <update>');
  const install = commands.findIndex((line) => line.startsWith('sudo <apt-get> <install>'));
  assert.ok(update >= 0 && install > update, 'apt-get update must precede install');
  assert.ok(commands[install].includes('<--no-install-recommends>'), 'apt-get install needs --no-install-recommends');
});

function checkInstallVersions(commands) {
  for (const line of commands.split('\n')) {
    if (/^(?:sudo <npm>|npm).*<install>/.test(line)) {
      const packages = [...line.matchAll(/<([^>]+)>/g)].map((match) => match[1]);
      const option = packages.includes('--no-save') ? '--no-save' : '--global';
      const start = packages.indexOf(option) + 1;
      for (const pkg of packages.slice(start)) {
        assert.match(pkg, /^.+@\d+\.\d+\.\d+$/, `npm package needs a fixed version: ${pkg}`);
      }
    } else if (line.startsWith('python3 <-m> <pip> <install>')) {
      for (const [, pkg] of line.matchAll(/<([^>-][^>]*)>/g)) {
        if (['pip', 'install'].includes(pkg)) continue;
        assert.match(pkg, /^.+==\d+\.\d+\.\d+$/, `pip package needs a fixed version: ${pkg}`);
      }
    } else if (line.startsWith('go <install>')) {
      assert.match(line, /^go <install> <.+@v\d+\.\d+\.\d+>$/, 'Go tool needs a fixed version');
    }
  }
}

// Given installed packages, when their commands run with stubs, then versions are exact.
test('setup pins every npm, pip and Go install', () => {
  checkInstallVersions(setupCommands());
});
for (const [name, before, after] of [
  ['npm', 'typescript@5.9.3', 'typescript@latest'],
  ['pip', 'pytest==9.2.0', 'pytest'],
  ['Go', 'gofumpt@v0.8.0', 'gofumpt@latest'],
]) {
  test(`setup rejects an unpinned ${name} install`, () => {
    const source = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
    assert.throws(() => checkInstallVersions(setupCommands(source.replaceAll(before, after))));
  });
}

const moduleProviders = {
  'FFI::Platypus': 'libffi-platypus-perl',
  'Test2::V0': 'libtest2-suite-perl',
  pytest: 'pytest',
  testthat: 'r-cran-testthat',
  '@types/node': '@types/node',
  'typescript-eslint': 'typescript-eslint',
};
function checkSetupModule(commands, name) {
  const provider = moduleProviders[name];
  assert.ok(provider, `no setup provider for gate module ${name}`);
  assert.ok(commands.includes(`<${provider}>`) || commands.includes(`<${provider}@`) ||
    commands.includes(`<${provider}==`), `setup does not install module ${name}`);
}

// Given module checks in the gate, when setup runs, then their packages are installed.
test('setup covers each module required by the gate', () => {
  const modules = [
    ...[...gateSource.matchAll(/perl -M([\w:]+)/g)].map((match) => match[1]),
    ...[...gateSource.matchAll(/python3 -c 'import (\w+)'/g)].map((match) => match[1]),
    ...[...gateSource.matchAll(/required package ([\w@/-]+) is not installed/g)].map((match) => match[1]),
  ];
  assert.ok(modules.length > 0);
  const commands = setupCommands();
  for (const name of modules) checkSetupModule(commands, name);
});
for (const [name, provider] of Object.entries(moduleProviders)) {
  test(`setup coverage names removed module ${name}`, () => {
    const source = readFileSync('.github/workflows/gate-setup.sh', 'utf8');
    const changed = source.replaceAll(provider, 'removed-provider');
    assert.throws(() => checkSetupModule(setupCommands(changed), name), (error) => error.message.includes(name));
  });
}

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
  assert.deepEqual(targets(native), targets(cRelease));
  const runners = (text) => [...text.matchAll(/-? ?os: (\S+)/g)].map((m) => m[1]);
  assert.deepEqual(runners(native), runners(cRelease.slice(0, cRelease.indexOf("\n  release:"))));
  const replay = workflow.slice(workflow.indexOf("\n  replay:"), workflow.indexOf("\n  publish:"));
  assert.deepEqual(runners(replay), runners(native));
  assert.match(replay, /name: java-jars/);
  assert.match(replay, /-Djava.library.path=/);
  assert.match(replay, /CoverageTest ReplayTest ErrorTest ThreadTest JarTest/);
  assert.match(workflow, /merge-multiple: true/);
  for (const line of workflow.split("\n").filter((l) => /^\s*-?\s*uses:/.test(l))) {
    assert.match(line, /uses: (actions\/(checkout|upload-artifact|download-artifact)|dtolnay\/rust-toolchain)@[a-f0-9]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\.github\/workflows\//);
  }
});
