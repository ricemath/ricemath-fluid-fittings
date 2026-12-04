// Regression tests of the gate prerequisite block and the workflow pin step.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";

const gate = resolve("tools/gate.sh");
const TOOLS = [
  "c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go", "gofumpt", "goimports",
  "golangci-lint", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "node", "octave", "perl",
  "perlcritic", "perltidy", "podchecker", "prove", "python3", "ruff", "rustup", "staticcheck",
  "tsc", "wine", "x86_64-w64-mingw32-gcc",
];
const TARGETS = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function stub(bin, name, body) {
  const path = join(bin, name);
  writeFileSync(path, `#!/bin/sh\n${body}\n`);
  chmodSync(path, 0o755);
}

// Runs the gate over a bin folder of stubs. `missing` is a tool left out,
// `targets` the list rustup prints (null: rustup fails), `badModule` a Perl module that fails.
function runGate({ missing = "", targets = TARGETS, badModule = "", noPytest = false, localPerl = false } = {}) {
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
test("gate includes local Perl modules before checking prerequisites", () => {
  const result = runGate({ localPerl: true });
  assert.equal(result.status, 73);
  assert.match(result.out, /unexpected cargo invocation/);
  assert.doesNotMatch(result.out, /required Perl module/);
});

test("XLL and harness link the GCC runtime statically", () => {
  const source = readFileSync(gate, "utf8");
  const commands = source.split("\n").filter((line) => line.startsWith('"$XLL_CC" $XLL_FLAGS'));
  assert.equal(commands.length, 2);
  for (const command of commands) {
    assert.match(command, /\s-static-libgcc\s/);
  }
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
