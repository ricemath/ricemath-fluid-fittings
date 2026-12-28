#!/usr/bin/env bash
# Kotlin gate: build the package over the Java package, run the tests and the page examples.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }

fail() { echo "Kotlin gate: $*" >&2; exit 1; }

command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home=$(dirname "$(readlink -f "$(command -v kotlinc)")")/..
stdlib="$kotlin_home/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/lib"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-fluid-fittings-capi
lib="$PWD/target/release/libricemath_fluid_fittings_capi.so"
[ -f "$lib" ] || fail "the C library was not built"

# The replay data is tests/fixtures/values.tsv and values_f32.tsv, the files of the Java step.
python3 -I -c 'import shutil; shutil.rmtree("target/kotlin", ignore_errors=True)'
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/test target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/fluidfittings/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/fluidfittings/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:target/kotlin/classes" -d target/kotlin/test \
  kotlin/src/test/kotlin/*.kt

run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-fittings.lib="$lib" \
    -cp "target/kotlin/java:target/kotlin/classes:$1:$stdlib" "${@:2}"
}
for kotlin_test in coverage replay errors page; do
  run_java target/kotlin/test TestMainKt "$kotlin_test"
done

# The examples of the page: each kotlin block is followed by its output block.
count=$(python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("kotlin/README.md").read_text()
pairs = re.findall(r"```kotlin\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL)
for i, (code, output) in enumerate(pairs):
    Path(f"target/kotlin/example/Ex{i}.kt").write_text(code)
    Path(f"target/kotlin/example/Ex{i}.expected").write_text(output)
print(len(pairs))
PY
)
[ "$count" -ge 1 ] || fail "the page has no example with an output"
for ((i = 0; i < count; i++)); do
  mkdir -p "target/kotlin/example/o$i"
  kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:target/kotlin/classes" \
    -d "target/kotlin/example/o$i" "target/kotlin/example/Ex$i.kt"
  run_java "target/kotlin/example/o$i" "Ex${i}Kt" >"target/kotlin/example/Ex$i.actual"
  diff "target/kotlin/example/Ex$i.expected" "target/kotlin/example/Ex$i.actual" \
    || fail "the output of example $i differs from the page"
done
echo "Kotlin gate: ok ($count page examples)"
