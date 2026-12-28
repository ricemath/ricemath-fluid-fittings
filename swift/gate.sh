#!/usr/bin/env bash
# Swift gate: build the package over the C library, run the tests and the page example.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "Swift gate: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-fluid-fittings-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_fluid_fittings_capi.so" ] || fail "the C library was not built"

# The replay data is tests/fixtures/values.tsv and values_f32.tsv, the files of the Java step.
# The tests read them from the repository; they are not made by a command of the Java step.
for data in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv docs/withdrawn.txt; do
  [ -f "$data" ] || fail "the replay data $data is missing"
done

mkdir -p target/swift
flags=(--scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

swift build --package-path swift "${flags[@]}" 2>&1 | tee target/swift/build.log
grep -qi "warning:" target/swift/build.log && fail "the build printed a warning"

swift test --package-path swift "${flags[@]}" 2>&1 | tee target/swift/test.log
grep -Eq "^[[:space:]]*Executed [0-9]+ tests?, with 0 failures" target/swift/test.log \
  || fail "the XCTest summary line is missing or has failures"
executed=$(grep -E "^[[:space:]]*Executed [0-9]+ tests?," target/swift/test.log | tail -1 \
  | sed -E 's/^[[:space:]]*Executed ([0-9]+) tests?,.*/\1/')
[ "${executed:-0}" -ge 1 ] || fail "no test was executed"
grep -Eqi "skipped" target/swift/test.log && fail "a test was skipped"

# The example of the page: the first swift block is the program, the text block after it is its output.
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("swift/README.md").read_text()
pairs = re.findall(r"```swift\n((?:(?!```).)*)```\n\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL)
if not pairs:
    raise SystemExit("Swift gate: the page has no example with an output")
code, output = pairs[0]
program = Path("swift/Sources/RiceMathFluidFittingsExample/main.swift").read_text()
if program != code:
    raise SystemExit("Swift gate: the example of the page is not the example program")
Path("target/swift/example.expected").write_text(output)
PY
"$PWD/target/swift/debug/RiceMathFluidFittingsExample" >target/swift/example.actual
diff target/swift/example.expected target/swift/example.actual \
  || fail "the output of the example differs from the page"
echo "Swift gate: ok ($executed tests, the page example)"
