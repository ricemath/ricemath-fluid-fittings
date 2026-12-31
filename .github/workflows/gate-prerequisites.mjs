// Regression tests of the gate prerequisite block and the workflow pin step.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const gate = resolve("tools/gate.sh");
const TOOLS = [
  "aarch64-linux-gnu-gcc", "qemu-aarch64", "c++", "cargo", "cc", "clang-tidy", "cppcheck", "dotnet", "g++", "gcc", "go", "gofumpt", "goimports",
  "golangci-lint", "java", "javac", "javadoc", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "node", "octave", "perl",
  "perlcritic", "perltidy", "podchecker", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck",
  "tsc", "wine", "x86_64-w64-mingw32-gcc", "gfortran", "fpm", "maturin", "gprbuild", "gnatformat", "gnatcheck", "gnatprove", "eslint", "prettier",
];
const TARGETS = ["aarch64-unknown-linux-gnu", "thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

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
    if (missing.split(",").includes(tool)) continue;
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
  assert.ok(r.err.includes(`MISSING TOOL: ${message}`), r.err);
  assert.ok(!r.out.includes("SKIPPED"));
  assert.ok(!r.out.includes("GATE GREEN"));
  assert.ok(!r.out.includes("unexpected cargo invocation"));
}

for (const tool of TOOLS) {
  test(`gate stops when ${tool} is missing`, () => {
    assertRefused(runGate({ missing: tool }), tool);
  });
}
for (const target of TARGETS) {
  test(`gate stops when Rust target ${target} is missing`, () => {
    const rest = TARGETS.filter((t) => t !== target);
    assertRefused(runGate({ targets: rest }), `Rust target ${target} (rustup target add ${target})`);
  });
}
test("gate stops when rustup fails", () => {
  const r = runGate({ targets: null });
  assert.equal(r.status, 1);
  assert.ok(r.err.includes("gate: ERROR: cannot list installed Rust targets"), r.err);
});
// Given a PATH without two tools, when the gate starts, then one run names both.
test("gate names all missing tools at one time", () => {
  const r = runGate({ missing: "gcc,ruff" });
  assert.equal(r.status, 1);
  assert.ok(r.err.includes("MISSING TOOL: gcc\n"), r.err);
  assert.ok(r.err.includes("MISSING TOOL: ruff\n"), r.err);
  assert.ok(!r.out.includes("GATE GREEN"));
});
for (const mod of ["FFI::Platypus", "Test2::V0"]) {
  test(`gate stops when Perl module ${mod} is missing`, () => {
    assertRefused(runGate({ badModule: mod }), `Perl module ${mod}`);
  });
}
test("gate stops when pytest is missing", () => {
  assertRefused(runGate({ noPytest: true }), "Python module pytest");
});
test("gate stops when testthat is missing", () => {
  assertRefused(runGate({ noTestthat: true }), "R package testthat");
});
test("gate includes local Perl modules before checking prerequisites", () => {
  const result = runGate({ localPerl: true });
  assert.equal(result.status, 73);
  assert.match(result.out, /unexpected cargo invocation/);
  assert.doesNotMatch(result.out, /MISSING TOOL: Perl module/);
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

const GATE_IMAGE_DIGEST = "sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9";

// Given the CI workflow text, when checked, then the gate job runs in the shared image with a full checkout.
function checkGateWorkflow(workflow) {
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/m);
  assert.ok(workflow.includes(`image: ghcr.io/ricemath/ricemath-gate@${GATE_IMAGE_DIGEST}\n`), "image must use the pinned digest");
  assert.match(workflow, /- uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
  assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  assert.doesNotMatch(workflow, /dtolnay|setup-node|setup-go|apt-get|rustup|RUSTUP_TOOLCHAIN/);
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
  assert.equal((workflow.match(/uses:/g) ?? []).length, 1);
}

// Given the CI workflow, when inspected, then the gate job uses the image by digest with fetch-depth 0 and safe.directory.
test("CI runs the gate in the shared image by digest with a full checkout", () => {
  checkGateWorkflow(readFileSync(".github/workflows/ci.yml", "utf8"));
  const result = spawnSync("/bin/bash", [gate, "--check-pins", resolve(".github/workflows")], { encoding: "utf8" });
  assert.equal(result.status, 0, result.stderr);
});

// Given a mutated CI workflow, when checked, then a tag instead of a digest, a shallow checkout or a missing safe.directory fails.
const gateWorkflowMutations = {
  "image tag instead of digest": (w) => w.replace(`@${GATE_IMAGE_DIGEST}`, ":latest"),
  "shallow checkout": (w) => w.replace("          fetch-depth: 0\n", ""),
  "missing safe.directory": (w) => w.replace(/ *- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/, ""),
  "tool installation step": (w) => w.replace("      - run: bash .github/workflows/gate-setup.sh", "      - run: sudo apt-get install -y gfortran\n      - run: bash .github/workflows/gate-setup.sh"),
};
for (const [name, mutate] of Object.entries(gateWorkflowMutations)) {
  test(`CI gate workflow rejects a ${name} mutation`, () => {
    const workflow = readFileSync(".github/workflows/ci.yml", "utf8");
    const invalid = mutate(workflow);
    assert.notEqual(invalid, workflow);
    assert.throws(() => checkGateWorkflow(invalid), { name: "AssertionError" });
  });
}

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

// Given the release workflow, when checked, then it publishes by trusted publishing from a v tag with no stored secret.
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule/);
  assert.doesNotMatch(workflow, /secrets\./);
  const publish = workflow.match(/^  publish-crate:\n(?:(?!^  \S)[\s\S])*/m)?.[0] ?? "";
  const check = workflow.slice(workflow.indexOf("\n  check:"), workflow.indexOf("\n  publish-crate:"));
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  assert.equal((workflow.match(/id-token: write/g) ?? []).length, 1);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(check, /if: startsWith\(github\.ref, 'refs\/tags\/'\)/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(publish, /"https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
  assert.match(publish, /^        id: exists$/m);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /^        id: auth$/m);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v\d/);
  assert.equal((workflow.match(/CARGO_REGISTRY_TOKEN:/g) ?? []).length, 1);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => /^run: cargo publish --locked$/m.test(step));
  assert.equal(publishSteps.length, 1);
  assert.match(publishSteps[0], /^        if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publishSteps[0], /^        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  for (const line of workflow.split("\n").filter((l) => /^\s*-?\s*uses:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # (v\d|stable)/, line);
  }
}

test("release workflow publishes from a v tag by trusted publishing with no stored secret", () => {
  checkReleaseWorkflow(readFileSync(".github/workflows/release.yml", "utf8"));
});

// Given a mutated release workflow, when checked, then a stored secret, a misplaced id-token or a missing environment fails.
const releaseMutations = {
  "stored secret": (w) => w.replace("${{ steps.auth.outputs.token }}", "${{ secrets.CARGO_REGISTRY_TOKEN }}"),
  "id-token in the check job": (w) => w
    .replace("      id-token: write\n", "")
    .replace("    runs-on: ubuntu-24.04\n    steps:", "    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:"),
  "missing environment": (w) => w.replace("    environment: crates-io\n", ""),
};
for (const [name, mutate] of Object.entries(releaseMutations)) {
  test(`release workflow rejects a ${name} mutation`, () => {
    const workflow = readFileSync(".github/workflows/release.yml", "utf8");
    const invalid = mutate(workflow);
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

test('setup fetches every tracked Cargo.lock with its manifest and --locked', () => {
  const locks = spawnSync('git', ['ls-files', 'Cargo.lock', '*/Cargo.lock'], { encoding: 'utf8' });
  assert.equal(locks.status, 0, locks.stderr);
  const commands = setupCommands();
  for (const lock of locks.stdout.trim().split('\n')) {
    // The setup passes "$folder/Cargo.toml", so the root lockfile gives ./Cargo.toml.
    const manifest = lock === 'Cargo.lock' ? './Cargo.toml' : lock.replace(/Cargo.lock$/, 'Cargo.toml');
    assert.ok(commands.includes(`cargo <fetch> <--locked> <--manifest-path> <${manifest}>`), `${manifest}: ${commands}`);
  }
});

test('setup also fetches a new independent lockfile without a setup edit', () => {
  const commands = setupCommands(undefined, ['Cargo.lock', 'python/pyo3/Cargo.lock', 'extra/Cargo.lock']);
  assert.ok(commands.includes('cargo <fetch> <--locked> <--manifest-path> <extra/Cargo.toml>'));
});

// Given the setup script, when its commands run with stubs, then it installs no tool: only cargo fetch runs.
function checkSetupInstallsNoTool(source) {
  assert.doesNotMatch(source, /apt-get|\bapt\b|\bsudo\b|rustup|\bnpm\b|\bpip\b|\bgo install\b|\bcurl\b|\bwget\b|\bbrew\b/);
  const commands = setupCommands(source).split("\n").filter(Boolean);
  assert.ok(commands.length > 0, "setup must fetch at least one manifest");
  for (const line of commands) {
    assert.match(line, /^cargo <fetch> <--locked> <--manifest-path> <[^>]+\/?Cargo\.toml>$/, line);
  }
}

test("gate-setup.sh installs no tool", () => {
  checkSetupInstallsNoTool(readFileSync(".github/workflows/gate-setup.sh", "utf8"));
});

// Given a setup script that installs a tool, when checked, then the check fails.
for (const [name, line] of [
  ["apt package", "sudo apt-get install -y gfortran"],
  ["npm package", "npm install -g typescript@5.9.3"],
  ["Rust target", "rustup target add wasm32-unknown-unknown"],
]) {
  test(`gate-setup.sh rejects an installed ${name}`, () => {
    const source = readFileSync(".github/workflows/gate-setup.sh", "utf8");
    assert.throws(() => checkSetupInstallsNoTool(`${source}\n${line}\n`));
  });
}
