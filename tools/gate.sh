#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$JS_TOOLS/node_modules/.bin:$PATH"
cd "${BASH_SOURCE[0]%/*}/.."
export CARGO_NET_OFFLINE=true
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

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
step "workflow actions are pinned by full commit hash"
check_workflow_pins .github/workflows

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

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
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is equal to docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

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

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=

step "Go: build, vet, standard library only (go/)"
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod || exit 1
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly types check and fixture replay"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: the target wasm32-unknown-unknown is not installed; WebAssembly types check and fixture replay"
else
  cargo build --offline --locked $J --release -p ricemath-fluid-fittings-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm target/wasm/
  node wasm/tests/check-types.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; WebAssembly example"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: the target wasm32-unknown-unknown is not installed; WebAssembly example"
else
  node wasm/js/example.mjs target/wasm/ricemath_fluid_fittings_wasm.wasm > target/wasm/example.actual
  awk 'f==0 && $0=="<!-- expected output of wasm/js/example.mjs -->" {f=1; next} f==1 && $0=="```text" {f=2; next} f==2 && $0=="```" {exit} f==2 {print}' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  diff -u target/wasm/example.expected target/wasm/example.actual
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml python
  ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' >/dev/null 2>&1; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

step "Perl: perl -c and podchecker (perl/)"
if have perl; then
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort | while read -r f; do
    perl -Iperl/lib -c "$f"
  done
  if have podchecker; then
    find perl -type f -name '*.pm' | sort | while read -r f; do
      rc=0
      out=$(podchecker -warnings -warnings "$f" 2>&1) || rc=$?
      if [ "$rc" -ne 0 ] || printf '%s\n' "$out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
        printf '%s\n' "$out"
        echo "podchecker failed on $f"
        exit 1
      fi
    done
  fi
fi

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 | xargs -0 grep -nE '##[[:space:]]*no critic' | grep -vE '## no critic \([A-Za-z]+::[A-Za-z:]+\) -- .+'; then
  echo "a '## no critic' line needs a named policy and a ' -- ' reason"
  exit 1
fi
if have perlcritic; then
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort | while read -r f; do
    perlcritic --profile perl/.perlcriticrc "$f"
  done
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort | while read -r f; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: FFI::Platypus is not installed; Perl tests"
elif ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
  echo "SKIPPED: Test2::V0 is not installed; Perl tests"
else
  cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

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
  if have "$tool"; then
    if "$tool" --help | grep -q -- --ci; then "$tool" --ci matlab; else "$tool" matlab; fi
  fi
done
printf 'MATLAB lint: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: MEX gateway C lint"
matlab_start=$SECONDS
if have mkoctfile; then
  MATLAB_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  MATLAB_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
  if have gcc; then gcc -std=c99 $MATLAB_W -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$MATLAB_INC" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$MATLAB_INC"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi
printf 'MATLAB C lint: %s seconds\n' "$((SECONDS - matlab_start))"
step "MATLAB: mkoctfile --mex build and Octave tests"
matlab_start=$SECONDS
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-fluid-fittings-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidfittings_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi
printf 'MATLAB build and tests: %s seconds\n' "$((SECONDS - matlab_start))"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
excel_start=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
find excel -type f \( -name '*.ts' -o -name '*.mjs' \) -print0 | xargs -0 awk '
  /eslint-disable/ && $0 !~ /\/\/ eslint-disable-next-line [@a-zA-Z0-9_\/-]+(, *[@a-zA-Z0-9_\/-]+)* -- [^[:space:]]/ {
    print FILENAME ":" FNR ": eslint-disable requires a named rule and a -- reason"
    bad = 1
  }
  END { exit bad }
'
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed; Excel eslint"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
if ! command -v node >/dev/null 2>&1; then
  echo "SKIPPED: node is not installed; Excel custom functions"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: the target wasm32-unknown-unknown is not installed; Excel custom functions"
else
  RICEMATH_FLUID_FITTINGS_WASM="$PWD/target/wasm/ricemath_fluid_fittings_wasm.wasm" RICEMATH_FLUID_FITTINGS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  command -v "$XLL_CC" >/dev/null 2>&1 || { echo "SKIPPED: $XLL_CC is not installed; $1"; return 1; }
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || {
    echo "SKIPPED: Rust target $XLL_TARGET is not installed; $1"; return 1;
  }
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
xll_start=$SECONDS
step "XLL: capi static library (windows-gnu)"
if xll_ready "capi static library"; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-fittings-capi
fi
step "XLL: cross build with -Werror"
if xll_ready "cross build"; then
  mkdir -p target/xll
  XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-fittings-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
  NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -1)
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_fittings_capi.a"
  "$XLL_CC" $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidfittings.xll
  "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready "clang-tidy and cppcheck"; then
  XLL_SYSTEM_INCLUDE=$("$XLL_CC" -print-sysroot)/mingw/include
  if [ ! -d "$XLL_SYSTEM_INCLUDE" ]; then XLL_SYSTEM_INCLUDE=/usr/x86_64-w64-mingw32/include; fi
  if have clang-tidy; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM_INCLUDE"
  fi
  if have cppcheck; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
  fi
fi
step "XLL: UDF harness under wine"
if xll_ready "UDF harness under wine" && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidfittings.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"

printf '\nGATE GREEN\n'
