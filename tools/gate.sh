#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$JS_TOOLS/node_modules/.bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${BASH_SOURCE[0]%/*}/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { echo "gate: ERROR: $*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local listed
  listed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  case $'\n'"$listed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

# Each "uses:" line of a workflow must be OWNER/REPO[/PATH]@<40 hex> # TAG.
check_workflow_pins() {
  local dir=$1 f bad=0 line
  for f in "$dir"/*.yml; do
    [ -f "$f" ] || continue
    while IFS= read -r line; do
      if ! [[ $line =~ ^[[:space:]-]*uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[0-9a-f]{40}[[:space:]]+#[[:space:]]*[^[:space:]] ]]; then
        echo "$f: action is not pinned by a full commit hash: $line" >&2
        bad=1
      fi
    done < <(grep -E '^[[:space:]-]*uses:' "$f" || true)
  done
  return "$bad"
}
if [ "${1:-}" = "--check-pins" ]; then check_workflow_pins "${2:?directory}"; exit; fi

# GitHub retired the macOS runners macos-13 and macos-14: a job on one of them never gets a runner or
# stops with "configuration not supported". No workflow file may name them (use macos-15, macos-15-intel).
check_macos_runners() {
  local dir=$1 f bad=0
  for f in "$dir"/*.yml "$dir"/*.yaml; do
    [ -f "$f" ] || continue
    if grep -n -E '\bmacos-1[34]\b' "$f" >&2; then
      echo "$f: retired macOS runner (use macos-15 or macos-15-intel)" >&2
      bad=1
    fi
  done
  return "$bad"
}
if [ "${1:-}" = "--check-runners" ]; then check_macos_runners "${2:?directory}"; exit; fi

# The PyPI publish job of wheels.yml: plain text parse, no YAML dependency. Triggers only on py-v*
# and workflow_dispatch; job publish needs the build job, uses environment pypi, the version check and
# pypa/gh-action-pypi-publish; id-token: write appears only in job publish.
check_publish_job() {
  python3 -I - "$1" <<'PYPUBLISH'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
lines = text.splitlines()


def fail(message):
    sys.exit(f"wheels.yml publish: {message}")


trigger = [i for i, line in enumerate(lines) if line.startswith("on:")]
if not trigger:
    fail("no on: block")
end = next((i for i in range(trigger[0] + 1, len(lines)) if re.match(r"^\S", lines[i])), len(lines))
on_block = "\n".join(lines[trigger[0]:end])
if '"py-v*"' not in on_block or "workflow_dispatch:" not in on_block:
    fail("triggers must include tags py-v* and workflow_dispatch")
if re.search(r'"v\*"|pull_request', on_block):
    fail("a v* tag or pull_request trigger is not allowed")

starts = [i for i, line in enumerate(lines) if re.fullmatch(r"  publish:\s*", line)]
if len(starts) != 1:
    fail("exactly one job publish is required")
body = []
for line in lines[starts[0] + 1:]:
    if re.match(r"^  \S", line) or re.match(r"^\S", line):
        break
    body.append(line)
job = "\n".join(body)
if not re.search(r"^    needs:\s*\[?\s*wheels\b", job, re.M):
    fail("job publish must need the build job wheels")
if "startsWith(github.ref, 'refs/tags/py-v')" not in job:
    fail("job publish must run only on refs/tags/py-v")
if not re.search(r"^      name: pypi\s*$", job, re.M):
    fail("environment name must be pypi")
if "url: https://pypi.org/p/pyrmathfluidfittings" not in job:
    fail("environment url must be https://pypi.org/p/pyrmathfluidfittings")
if "id-token: write" not in job:
    fail("job publish needs id-token: write")
if "python/pyproject.toml" not in job or "GITHUB_REF_NAME" not in job:
    fail("the version check against the tag is missing")
if "pypa/gh-action-pypi-publish@" not in job or "packages-dir: dist" not in job:
    fail("publish step with packages-dir dist is missing")
if "pattern: wheels-*" not in job:
    fail("download of wheels-* artifacts is missing")
if text.count("id-token: write") != 1:
    fail("id-token: write is allowed only in job publish")
PYPUBLISH
}
if [ "${1:-}" = "--check-publish" ]; then check_publish_job "${2:?file}"; exit; fi

# Read only the scalar CFF fields used by this seed; no YAML dependency.
check_release_files() {
  python3 -I - "$1" <<'PYRELEASE'
import json
import re
import sys
from pathlib import Path


def check(directory):
    root = Path(directory)
    zenodo = json.loads((root / ".zenodo.json").read_text(encoding="utf-8"))
    fields = {}
    for line in (root / "CITATION.cff").read_text(encoding="utf-8").splitlines():
        match = re.fullmatch(r"(\s*(?:- )?)([a-z-]+):\s*(.*?)\s*", line)
        if not match:
            continue
        indent, key, raw = match.groups()
        if key in {"orcid", "doi", "date-released"} and raw != '""':
            raise ValueError(f"CITATION.cff: {key} must be absent or an empty string")
        if not indent and key in {"cff-version", "title", "license"}:
            if key in fields:
                raise ValueError(f"CITATION.cff: duplicate {key}")
            fields[key] = json.loads(raw) if raw.startswith('"') else raw
    if fields.get("cff-version") != "1.2.0":
        raise ValueError("CITATION.cff: cff-version must be 1.2.0")
    if not fields.get("title") or zenodo.get("title") != fields["title"]:
        raise ValueError("release titles must be nonempty and equal")
    if any(data.get("license") != "MIT OR Apache-2.0" for data in (fields, zenodo)):
        raise ValueError("release licenses must be MIT OR Apache-2.0")
    if any(zenodo.get(key) != "" for key in ("doi", "publication_date")):
        raise ValueError(".zenodo.json: doi and publication_date must be empty strings")
    creators = zenodo.get("creators")
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json: creators must be a nonempty list")
    if any(creator.get("orcid") != "" for creator in creators):
        raise ValueError(".zenodo.json: each creator orcid must be an empty string")


try:
    check(sys.argv[1])
except (OSError, ValueError, AttributeError, TypeError) as error:
    sys.exit(f"release files: {error}")
PYRELEASE
}
if [ "${1:-}" = "--check-release-files" ]; then check_release_files "${2:?directory}"; exit; fi

# The crates.io package: only allowed paths, the required files, and a size under the limit.
check_crate_package() {
  (cd "$1" && python3 -I - <<'PYPACKAGE'
import fnmatch
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

# Paths outside src/, tests/ and examples/ that a test reads (Cargo.toml `include`): none.
EXTRA = ()
FIXED = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in FIXED or path.startswith(("src/", "tests/", "examples/")):
        return True
    return any(fnmatch.fnmatchcase(path, pattern) for pattern in EXTRA)


def main():
    command = ["cargo", "package", "--list", "--allow-dirty", "--offline"]
    try:
        result = subprocess.run(command, capture_output=True, text=True, check=False)
    except OSError as error:
        return f"crates.io package: cannot run cargo: {error}"
    if result.returncode != 0:
        return f"crates.io package: cargo package --list failed: {result.stderr.strip()}"
    paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
    for path in paths:
        if not allowed(path):
            return f"crates.io package: path is not allowed: {path}"
    for path in REQUIRED:
        if path not in paths:
            return f"crates.io package: required file is missing: {path}"
    handle, name = tempfile.mkstemp(suffix=".tar.gz")
    os.close(handle)
    try:
        with tarfile.open(name, "w:gz") as archive:
            for path in paths:
                if Path(path).is_file():
                    archive.add(path)
        size = os.path.getsize(name)
    finally:
        os.unlink(name)
    if size > LIMIT:
        return f"crates.io package: archive is {size} bytes, more than {LIMIT}"
    print(f"crates.io package: {len(paths)} files, archive {size} bytes")
    return 0


sys.exit(main())
PYPACKAGE
  )
}
if [ "${1:-}" = "--check-crate-package" ]; then check_crate_package "${2:?directory}"; exit; fi

# Test the crate package as a user gets it: unpack the one .crate in a new folder outside the
# repository and run its tests there with a PATH that has only the Rust build tools (no python3,
# node or git). The core crate 0.1.3 is not on crates.io yet and cargo ignores [patch.crates-io] of a
# package, so the copy of vendor/generated/num-core in the unpacked folder is only for this test.
check_package_tests() {
  local repo=$PWD cfg='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
  local work crate_dir tool bin found out count
  local -a crates
  rm -f "$repo"/target/package/ricemath-fluid-fittings-*.crate
  nice -n 10 cargo package --no-verify --allow-dirty --offline --config "$cfg" >/dev/null 2>&1 \
    || fail "cargo package failed"
  crates=("$repo"/target/package/ricemath-fluid-fittings-*.crate)
  [ "${#crates[@]}" -eq 1 ] && [ -f "${crates[0]}" ] || fail "expected exactly one .crate file"
  work=$(mktemp -d)
  bin="$work/bin"
  mkdir -p "$bin"
  tar -xzf "${crates[0]}" -C "$work"
  crate_dir=$(echo "$work"/ricemath-fluid-fittings-*/)
  mkdir -p "$crate_dir/vendor/generated"
  cp -R "$repo/vendor/generated/num-core" "$crate_dir/vendor/generated/num-core"
  for name in cargo rustc cc gcc ld as ar; do
    found=$(command -v "$name" || true)
    if [ -n "$found" ]; then ln -s "$found" "$bin/$name"; fi
  done
  out="$work/test.log"
  (cd "$crate_dir" && nice -n 10 env PATH="$bin" CARGO_TARGET_DIR="$repo/target/package-test" \
    "$bin/cargo" test --offline --config "$cfg" $J >"$out" 2>&1) \
    || { tail -n 40 "$out"; fail "tests of the unpacked package failed"; }
  count=$(grep -E '^test result: ok\. [0-9]+ passed' "$out" | awk '{n += $4} END {print n + 0}')
  [ "$count" -gt 0 ] || fail "no test ran in the unpacked package"
  echo "unpacked package: $count tests passed"
  rm -rf "$work"
}

# Ada tools are optional. All compiler and proof output stays outside ada/.
ada_tool() { command -v "$1" >/dev/null 2>&1; }
ada_run() {
  local tool=$1; shift
  if ! ada_tool gprbuild; then echo "SKIPPED: gprbuild"
  elif ! ada_tool "$tool"; then echo "SKIPPED: $tool"
  else nice -n 10 "$tool" "$@"
  fi
}
check_ada() {
  local build_dir="$PWD/target/ada" before after rc
  if [ -d "${HOME:-}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${HOME:-}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
  before=$(find ada -type f -exec cksum {} + | sort)
  step "Ada: build with warnings as errors"
  ada_run gprbuild -p -j2 -P ada/ricemath_fluid_fittings.gpr -XADA_BUILD_DIR="$build_dir"
  step "Ada: gnatformat --check"
  ada_run gnatformat --check -w 79 --no-project ada/src/*.ad? ada/tests/*.ad?
  step "Ada: gnatcheck"
  rc=0
  ada_run gnatcheck -P ada/ricemath_fluid_fittings.gpr -XADA_BUILD_DIR="$build_dir" -U -o "$build_dir/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules" || rc=$?
  if [ "$rc" -ne 0 ]; then
    local line found=0 re='^[^ :]+:[0-9]+:[0-9]+: '
    if [ -f "$build_dir/gnatcheck.out" ]; then
      while IFS= read -r line; do
        if [[ $line =~ $re ]]; then echo "$line"; found=1; fi
      done <"$build_dir/gnatcheck.out"
      if [ "$found" -eq 0 ]; then
        while IFS= read -r line; do echo "$line"; done <"$build_dir/gnatcheck.out"
      fi
    fi
    fail "gnatcheck exit $rc"
  fi
  step "Ada: SPARK silver, level 2"
  ada_run gnatprove -P ada/ricemath_fluid_fittings.gpr -XADA_BUILD_DIR="$build_dir" -U --level=2 --mode=silver -j2 --checks-as-errors=on
  step "Ada: AUnit tests (Float and Long_Float)"
  ada_run gprbuild -p -j2 -P ada/tests/tests.gpr -XADA_BUILD_DIR="$build_dir"
  if ada_tool gprbuild; then "$build_dir/bin/run_tests"; fi
  after=$(find ada -type f -exec cksum {} + | sort)
  [ "$before" = "$after" ] || fail "Ada build changed files under ada/"
}

check_ada_gate() {
  node --input-type=module <<'ADAGATE'
import assert from 'node:assert/strict';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
// Given optional Ada tools, run only the real gate's Ada section with tool stubs.
function runGate(missing = '', failBuild = false, dirtyBuild = false, checkFail = false) {
  const root = mkdtempSync(join(tmpdir(), 'ada-gate-'));
  function stub(name, body) {
    const path = join(root, 'bin', name);
    writeFileSync(path, `#!/bin/sh\n${body}\n`);
    chmodSync(path, 0o755);
  }
  try {
    for (const dir of ['bin', 'tools', 'ada', 'target/ada/bin'])
      mkdirSync(join(root, dir), { recursive: true });
    copyFileSync(resolve('tools/gate.sh'), join(root, 'tools/gate.sh'));
    stub('find', 'if [ -f ada/generated ]; then echo changed; else echo unchanged; fi');
    stub('sort', 'while IFS= read -r line; do printf \"%s\\n\" \"$line\"; done');
    stub('nice', 'shift 2\nexec "$@"');
    for (const tool of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove'].filter(t => t !== missing))
      stub(tool, checkFail && tool === 'gnatcheck' ?
        'for a; do case "$a" in -o) next=1;; *) if [ -n "$next" ]; then out=$a; next=; fi;; esac; done\nmkdir -p "$(dirname "$out")"\necho "ada/src/x.adb:7:4: goto statement" > "$out"\nexit 1' :
        failBuild && tool === 'gprbuild' ? 'exit 77' :
        `${dirtyBuild && tool === 'gprbuild' ? ': > ada/generated\n' : ''}echo '${tool}' "$@"`);
    stub('../target/ada/bin/run_tests', 'echo "AUnit stub"');
    return spawnSync('/bin/bash', [join(root, 'tools/gate.sh'), '--check-ada'], {
      encoding: 'utf8',
      env: { HOME: root, PATH: join(root, 'bin'), RICEMATH_JS_TOOLS: root },
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
for (const missing of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', '']) {
  test(`Given missing tool '${missing}', available Ada steps run and the gate ends green`, () => {
    const result = runGate(missing);
    assert.equal(result.status, 0, result.stderr);
    const skipped = result.stdout.match(/^SKIPPED: .*$/gm) ?? [];
    const expected = missing === 'gprbuild' ? Array(5).fill('SKIPPED: gprbuild') :
      missing ? [`SKIPPED: ${missing}`] : [];
    assert.deepEqual(skipped, expected);
    assert.match(result.stdout, /GATE GREEN\n$/);
    if (missing !== 'gprbuild') assert.match(result.stdout, /AUnit stub/);
    if (!missing) {
      assert.match(result.stdout, /gnatformat --check/);
      assert.match(result.stdout, /gnatcheck .*gnatcheck.rules/);
      assert.match(result.stdout, /gnatprove .*--level=2 --mode=silver/);
    }
  });
}
test('Given gnatcheck exit 1 with a report, the step stops and prints the finding', () => {
  const result = runGate('', false, false, true);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stdout, /^ada\/src\/x\.adb:7:4: goto statement$/m);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});
for (const [cause, failBuild, dirtyBuild, status] of [
  ['compiler failure', true, false, 77],
  ['build output under ada', false, true, 1],
]) {
  test(`Given ${cause}, the gate fails`, () => {
    const result = runGate('', failBuild, dirtyBuild);
    assert.equal(result.status, status, result.stderr);
    if (dirtyBuild) assert.match(result.stderr, /Ada build changed files under ada/);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}
ADAGATE
}
if [ "${1:-}" = "--check-ada-gate" ]; then check_ada_gate; exit; fi
if [ "${1:-}" = "--check-ada" ]; then check_ada; printf '\nGATE GREEN\n'; exit; fi

for tool in aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc gfortran fpm; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1 || fail "required R package testthat is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
step "workflow actions are pinned by full commit hash"
check_workflow_pins .github/workflows
step "action pins: no retired PyPI publish pin, every uses: sha is 40 hex"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows
step "workflows: no retired macOS runner"
check_macos_runners .github/workflows
step "wheels.yml: PyPI publish job (py-v* tag, trusted publishing, version check)"
check_publish_job .github/workflows/wheels.yml
step "npm.yml: publish only on an npm-v tag from environment npm; a manual run is a dry run (self-test, then the file)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "release files: CITATION.cff and .zenodo.json"
check_release_files .

step "crates.io package: file list and size"
check_crate_package .

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "user pages: plain words, footer and banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each in-scope function has a _u or _propagate form in the C header (standard-library check)"
python3 -I tools/check_uncertain_forms.py

step "withdrawn functions: each is in src/ with a Withdrawn rustdoc and the page link (standard-library check)"
python3 -I tools/check_withdrawn.py

step "no page code block calls a withdrawn function unless its part says so (standard-library check, with self-test)"
python3 -I tools/check_withdrawn_examples.py docs/withdrawn.txt .

step "bibliography: every public function shows its source and method (standard-library check)"
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "vendored ricemath-core matches its SNAPSHOT (self-test, then the folder)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] ; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "Ada coverage: every uncertainty form of the C header has an Ada form"
cargo test --offline --locked $J --test ada_coverage

# The minimum Rust version of Cargo.toml (rust-version) must build the library. The version is read from
# Cargo.toml, not written here again. Without the toolchain the step says so and the gate goes on; with
# CI=true a missing toolchain is a fault.
step "MSRV: cargo check --lib with the rust-version of Cargo.toml"
msrv=$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[ -n "$msrv" ] || fail "Cargo.toml has no rust-version"
if rustup toolchain list 2>/dev/null | awk -v v="$msrv" '$1 == v || $1 ~ ("^" v "\\.0-") || $1 ~ ("^" v "-") {found=1} END {exit !found}'; then
  echo "MSRV step: running cargo check with Rust $msrv"
  RUSTUP_TOOLCHAIN=$msrv CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "MSRV step: cargo check with Rust $msrv passed"
elif [ "${CI:-}" = "true" ]; then
  fail "Rust $msrv (rust-version of Cargo.toml) is not installed; CI requires it (rustup toolchain install $msrv)"
else
  echo "MSRV step: NOT RUN: Rust $msrv (rust-version of Cargo.toml) is not installed (rustup toolchain install $msrv)"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "crates.io package: unpacked package tests (no python3, node or git)"
check_package_tests

step "validation report is equal to docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "SIMD: benchmark document and README checks"
cargo test --offline --locked $J --bench batch
cargo test --offline --locked $J --bench plain_calls

step "SIMD: AVX2 and forced scalar batch tests, no_std fallback, lint checks"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: ARM64 NEON lint and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: C99 propagation test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/capi/propagate
target/capi/propagate
step "C library: C99 measured-call test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured
step "C library: parts list (SBOM) and pkg-config file of the archive"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fluid-fittings-capi "$BASICS_TMP/capi.cdx.json"
python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1])); assert d["bomFormat"] == "CycloneDX" and d["components"], "empty parts list"' "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_fluid_fittings_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_fluid_fittings_capi
BASICS_PC="$BASICS_TMP/pkg/lib/pkgconfig"
PKG_CONFIG_PATH="$BASICS_PC" pkg-config --cflags --libs ricemath_fluid_fittings_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$BASICS_PC" pkg-config --cflags --libs ricemath_fluid_fittings_capi) -lm -o "$BASICS_TMP/example"
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/example" > /dev/null
rm -rf "$BASICS_TMP"
step "Repository basics: self-test, then the check"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-fluid-fittings-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_fluid_fittings_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_fittings_capi -lm -o target/capi/example-shared
awk 'f==0 && $0=="<!-- expected output of capi/examples/example.c -->" {f=1; next} f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for fixture_copy in go/testdata/fixtures/*; do
  fixture_name=${fixture_copy##*/}
  if ! cmp -s "$fixture_copy" "tests/fixtures/$fixture_name"; then
    printf 'fixture copy differs: %s and %s\n' "tests/fixtures/$fixture_name" "$fixture_copy"
    exit 1
  fi
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
go_alone=$(mktemp -d)
git archive --format=tar HEAD go > "$go_alone/source.tar"
tar -xf "$go_alone/source.tar" -C "$go_alone"
(
  cd "$go_alone/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/fluid-fittings
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_alone"

step "Java: javac -Xlint:all -Werror, replay and coverage tests, javadoc -Xdoclint:all (java/)"
require_tool javac
require_tool java
require_tool javadoc
java_archive_tool=jar
require_tool "$java_archive_tool"
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
python3 -c 'import shutil; shutil.rmtree("target/java", ignore_errors=True)'
mkdir -p target/java/classes target/java/test target/java/doc
javac -Xlint:all -Werror --release 22 -d target/java/classes java/src/main/java/com/ricemath/fluidfittings/*.java
javac -Xlint:all -Werror --release 22 -cp target/java/classes -d target/java/test java/src/test/java/*.java
for java_test in CoverageTest ReplayTest ErrorTest ThreadTest com.ricemath.fluidfittings.UncertainTest com.ricemath.fluidfittings.OverloadTest com.ricemath.fluidfittings.DocExampleTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-fittings.lib="$PWD/target/release/libricemath_fluid_fittings_capi.so" -cp target/java/classes:target/java/test "$java_test"
done
java_doc=$(javadoc -Xdoclint:all --release 22 -quiet -d target/java/doc java/src/main/java/com/ricemath/fluidfittings/*.java 2>&1) || { printf '%s\n' "$java_doc"; exit 1; }
if printf '%s' "$java_doc" | grep -qi "warning"; then printf '%s\n' "$java_doc"; fail "javadoc printed a warning"; fi

step "C#: dotnet build and format check, replay, coverage, error and thread tests (csharp/)"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
python3 -c 'import shutil; shutil.rmtree("target/csharp", ignore_errors=True)'
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/Tests.csproj --configfile csharp/NuGet.config
dotnet build csharp/tests/Tests.csproj --no-restore -warnaserror
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" dotnet target/csharp/bin/Tests/Debug/net10.0/Tests.dll "$PWD"

step "C# package: dotnet pack into target/nuget, replay from that package with no library variable"
nuget_rid=$(python3 -c 'import platform; print({"Linux": "linux", "Darwin": "osx", "Windows": "win"}[platform.system()] + "-" + {"AMD64": "x64", "x86_64": "x64", "arm64": "arm64", "aarch64": "arm64"}[platform.machine()])')
python3 -c 'import shutil; shutil.rmtree("target/nuget", ignore_errors=True); shutil.rmtree("target/nuget-native", ignore_errors=True)'
mkdir -p "target/nuget-native/$nuget_rid/native"
cp target/release/libricemath_fluid_fittings_capi.so "target/nuget-native/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.FluidFittings.csproj -c Release -warnaserror -p:NativeRoot="$PWD/target/nuget-native" -o target/nuget
python3 -I csharp/check_package.py
env -u RICEMATH_FLUID_FITTINGS_LIB dotnet restore csharp/replay/Replay.csproj --configfile csharp/replay/NuGet.config -p:FluidFittingsVersion="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
env -u RICEMATH_FLUID_FITTINGS_LIB dotnet build csharp/replay/Replay.csproj --no-restore -warnaserror -p:FluidFittingsVersion="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
env -u RICEMATH_FLUID_FITTINGS_LIB dotnet target/csharp/bin/Replay/Debug/net10.0/Replay.dll "$PWD"

step "C# package: csharp/pack.sh packs target/csharp/pkg and replays the fixtures from that package"
bash csharp/pack.sh

step "Java jar: bundled native library, replay, platform error, cleanup and POM metadata"
java_platform=$(python3 - <<'PYJAVA'
import platform
os_name = {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}[platform.system()]
arch = {"AMD64": "x86_64", "x86_64": "x86_64", "arm64": "aarch64", "aarch64": "aarch64"}[platform.machine()]
print(os_name + "-" + arch)
PYJAVA
)
case "$java_platform" in
  windows-*) java_native=ricemath_fluid_fittings_capi.dll ;;
  macos-*) java_native=libricemath_fluid_fittings_capi.dylib ;;
  *) java_native=libricemath_fluid_fittings_capi.so ;;
esac
mkdir -p "target/java/resources/native/$java_platform"
cp "target/release/$java_native" "target/java/resources/native/$java_platform/"
"$java_archive_tool" --create --file target/java/fluid-fittings.jar -C target/java/classes . -C target/java/resources . -C . LICENSE-MIT -C . LICENSE-APACHE -C . NOTICE
(
  unset RICEMATH_FLUID_FITTINGS_LIB JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  for java_test in ErrorTest ThreadTest; do
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/java/fluid-fittings.jar:target/java/test "$java_test"
  done
)
node --test java/tests/jar.mjs

step "Ada: gate regression tests"
check_ada_gate
check_ada

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm target/wasm/fixture_results.tsv

step "SVERIF: fresh binding matrices"
SVERIF_BINDINGS=1 cargo test --offline --locked $J --test sverif d5_runtime_binding_matrix -- --nocapture

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm > target/wasm/example.actual
awk 'f==0 && $0=="<!-- expected output of wasm/js/example.mjs -->" {f=1; next} f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
RICEMATH_FLUID_FITTINGS_WASM="$PWD/target/wasm/ricemath_fluid_fittings_wasm.wasm" node --test wasm/tests/readme.mjs
node wasm/tests/uncertain.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: pyo3 module (python/pyo3): fmt, clippy, build, tests"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" cargo test --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
step "Python: wheel build (maturin, pyo3 abi3), fresh venv install, compiled-module check and replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
mkdir -p target/wheels
find target/wheels -maxdepth 1 -name 'pyrmathfluidfittings-*.whl' -delete
bash tools/python/stage_licences.sh
(cd python && maturin build --release --locked --offline --compatibility linux --out ../target/wheels)
wheels=(target/wheels/pyrmathfluidfittings-0.1.2-cp311-abi3-*.whl)
[ "${#wheels[@]}" -eq 1 ] && [ -f "${wheels[0]}" ] || fail "expected exactly one pyrmathfluidfittings-0.1.2-cp311-abi3-*.whl"
step "Python wheel: LICENSE-MIT, LICENSE-APACHE and NOTICE are the root files"
python3 -I tools/python/check_wheel_licences.py target/wheels
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "${wheels[0]}"
PYRMATH_WHEEL="$PWD/${wheels[0]}" PYRMATH_WHEEL_PYTHON="$PWD/target/wheel-venv/bin/python" cargo test --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --test pyo3_wheel -- --ignored

step "Python: pyo3 keep list is generated from the C headers"
python3 -I tools/gen_keep.py --check
step "Python: pyo3 module checks for free-threaded Python (cargo check, normal Python)"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded
step "Python: source package holds Rust sources and no built library, installs without a C library"
sdist_dir=target/sdist-gate
mkdir -p "$sdist_dir"
find "$sdist_dir" -maxdepth 1 -name '*.tar.gz' -delete
(cd python && maturin sdist --out "../$sdist_dir")
python3 -I tools/python/check_sdist.py "$sdist_dir"
cargo run --offline --locked --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > "$sdist_dir/fixture_results.tsv"
timeout 120 bash tools/python/sdist_install_check.sh "$sdist_dir" "$sdist_dir/fixture_results.tsv"

step "Perl: perl -c and podchecker (perl/)"
find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort | while read -r f; do
  perl -Iperl/lib -c "$f"
done
find perl -type f -name '*.pm' | sort | while read -r f; do
  rc=0
  out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$out"
    echo "podchecker failed on $f"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 | xargs -0 grep -nE '##[[:space:]]*no critic' | grep -vE '## no critic \([A-Za-z]+::[A-Za-z:]+\) -- .+'; then
  echo "a '## no critic' line needs a named policy and a ' -- ' reason"
  exit 1
fi
find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort | while read -r f; do
  perlcritic --profile perl/.perlcriticrc "$f"
done

step "Perl: perltidy -st shows no change"
find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort | while read -r f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test outside the repository"
repo_root=$PWD
perl_build=$(mktemp -d)
perl_unpack=$(mktemp -d)
cp -R perl/. "$perl_build/"
(cd "$perl_build" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$perl_build/Math-RiceMath-FluidFittings-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-FluidFittings-v0.1.2" && perl Makefile.PL && RICEMATH_FLUIDFITTINGS_LIB="$repo_root/target/release/libricemath_fluid_fittings_capi.so" make test)

step "Fortran: build and test the iso_c_binding package (fortran/) with fpm"
require_tool gfortran
require_tool fpm
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
for fixture_copy in fortran/test/fixtures/*; do
  fixture_name=${fixture_copy##*/}
  if ! cmp -s "$fixture_copy" "tests/fixtures/$fixture_name"; then
    printf 'fixture copy differs: %s and %s\n' "tests/fixtures/$fixture_name" "$fixture_copy"
    exit 1
  fi
done
fortran_before=$(find fortran -type f -not -path 'fortran/build/*' -exec cksum {} + | sort)
python3 -I fortran/gen/gen_fortran.py
fortran_after=$(find fortran -type f -not -path 'fortran/build/*' -exec cksum {} + | sort)
[ "$fortran_before" = "$fortran_after" ] || fail "the Fortran modules differ from the output of fortran/gen/gen_fortran.py"
fortran_lib="$PWD/target/release"
mkdir -p target/fortran
# Some fpm versions have no --build-dir: they print their usage and can exit 0.
# So fpm builds in fortran/build, and each test program must report its result.
(cd fortran && LD_LIBRARY_PATH="$fortran_lib" fpm test --link-flag "-L$fortran_lib") | tee target/fortran/test.log
grep -q 'all checks passed' target/fortran/test.log || fail "the Fortran tests did not report a result"
# The first run builds the example, so that the second run prints only its output.
(cd fortran && LD_LIBRARY_PATH="$fortran_lib" fpm run quickstart --example --link-flag "-L$fortran_lib" >/dev/null)
(cd fortran && LD_LIBRARY_PATH="$fortran_lib" fpm run quickstart --example --link-flag "-L$fortran_lib") | sed '/Project is up to date/d' > target/fortran/quickstart.actual
awk 'f==0 && $0=="<!-- expected output of fortran/examples/quickstart.f90 -->" {f=1; next} f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print}' fortran/README.md > target/fortran/quickstart.expected
test -s target/fortran/quickstart.expected
diff -u target/fortran/quickstart.expected target/fortran/quickstart.actual

step "COBOL: cobc -x -Wall builds the replay test and the example, both run against the C library (cobol/)"
require_tool cobc
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
cobol_before=$(find cobol -type f -exec cksum {} + | sort)
python3 -I cobol/gen/gen_cobol.py
cobol_after=$(find cobol -type f -exec cksum {} + | sort)
[ "$cobol_before" = "$cobol_after" ] || fail "the COBOL files differ from the output of cobol/gen/gen_cobol.py"
mkdir -p target/cobol
cobol_lib=target/release/libricemath_fluid_fittings_capi.a
cobc -x -free -Wall -fstatic-call -I cobol/copy -o target/cobol/replay cobol/test/replay.cob cobol/src/RMFFDISP.cob "$cobol_lib" -ldl -lpthread -lm
target/cobol/replay | tee target/cobol/replay.log
grep -q '^all checks passed$' target/cobol/replay.log || fail "the COBOL replay test did not report a result"
cobc -x -free -Wall -fstatic-call -I cobol/copy -o target/cobol/uncertain cobol/examples/uncertain.cob "$cobol_lib" -ldl -lpthread -lm
target/cobol/uncertain > target/cobol/uncertain.actual
diff -u cobol/examples/uncertain.expected target/cobol/uncertain.actual
cobc -x -free -Wall -fstatic-call -I cobol/copy -o target/cobol/functions cobol/examples/functions.cob "$cobol_lib" -ldl -lpthread -lm
target/cobol/functions > target/cobol/functions.actual
diff -u cobol/examples/functions.expected target/cobol/functions.actual
step "R: install the package (r/) and run the testthat tests"
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
mkdir -p target/r target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/perl/fixture_results.tsv
r_lib=$(mktemp -d)
R CMD INSTALL --no-docs --library="$r_lib" r
R_LIBS="$r_lib" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/perl/fixture_results.tsv" Rscript -e 'library(testthat); library(ricemathfluidfittings); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
R_LIBS="$r_lib" Rscript -e 'tools::checkRd("r/man/ricemathfluidfittings.Rd")'
rm -rf "$r_lib"

step "MATLAB: generated files match the C header"
matlab_start=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generation: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
matlab_start=$SECONDS
python3 -I - <<'PYTHON'
from pathlib import Path
import re
for path in Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: style exception requires a reason")
        if "pragma Justify" in line and not re.search(r'Justify\(mh_metric, "[^"\n]+", "[^"\n]*\S[^"\n]*"\);', line):
            raise SystemExit(f"{path}: metric exception requires a reason")
PYTHON
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab; else "$tool" matlab; fi
done
printf 'MATLAB lint: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: MEX gateway C lint"
matlab_start=$SECONDS
MATLAB_INC="$(mkoctfile -p OCTINCLUDEDIR)"
MATLAB_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $MATLAB_W -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$MATLAB_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$MATLAB_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c
printf 'MATLAB C lint: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: mkoctfile --mex build and Octave tests"
matlab_start=$SECONDS
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidfittings_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB build and tests: %s seconds\n' "$((SECONDS - matlab_start))"

excel_start=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
require_tool tsc
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required package @types/node is not installed"
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Expand filenames in the shell so no external listing can shorten or quote them.
(
  shopt -s globstar nullglob dotglob
  printf '%s\0' excel/**/*.ts excel/**/*.mjs
) | xargs -0 awk '
  /eslint-disable/ && $0 !~ /\/\/ eslint-disable-next-line [@a-zA-Z0-9_\/-]+(, *[@a-zA-Z0-9_\/-]+)* -- [^[:space:]]/ {
    print FILENAME ":" FNR ": eslint-disable requires a named rule and a -- reason"
    bad = 1
  }
  END { exit bad }
'
require_tool eslint
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required package typescript-eslint is not installed"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_FLUID_FITTINGS_WASM="$PWD/target/wasm/ricemath_fluid_fittings_wasm.wasm" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_start=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-fittings-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-fittings-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_fittings_capi.a"
# Keep the test artifacts independent of a GCC runtime DLL on the loader path.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidfittings.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM_INCLUDE=$("$XLL_CC" -print-sysroot)/mingw/include
if [ ! -d "$XLL_SYSTEM_INCLUDE" ]; then XLL_SYSTEM_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidfittings.xll target/xll/fixture_results.tsv tests/fixtures tests/data/uncertain_reference.tsv
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
