#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-fittings-capi
lib="$PWD/target/release/libricemath_fluid_fittings_capi.so"
test -f "$lib"

# The replay data are the files that the C# step reads: tests/fixtures/values.tsv,
# tests/fixtures/values_f32.tsv and tests/data/uncertain_reference.tsv. No command writes them.
python3 -c 'import shutil; shutil.rmtree("target/vb", ignore_errors=True)'
mkdir -p target/vb/nosrc

echo "Visual Basic: restore with an empty package source, build with warnings as errors"
for proj in vb/example/Example.vbproj vb/tests/RiceMath.FluidFittings.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

echo "Visual Basic: tests"
RICEMATH_FLUID_FITTINGS_LIB="$lib" dotnet target/vb/bin/RiceMath.FluidFittings.Vb.Tests/Release/net10.0/RiceMath.FluidFittings.Vb.Tests.dll "$PWD"

echo "Visual Basic: example of the page"
RICEMATH_FLUID_FITTINGS_LIB="$lib" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example.out
python3 -I - "$PWD" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
page = (root / "vb/README.md").read_text()
code = re.search(r"```vb\n(.*?)```\s+Output:\s+```text\n(.*?)```", page, re.DOTALL)
if code is None:
    sys.exit("vb/README.md: no example with its output")
source = (root / "vb/example/Program.vb").read_text()
if code.group(1).strip() != source.strip():
    sys.exit("vb/README.md: the example differs from vb/example/Program.vb")
if code.group(2).strip() != (root / "target/vb/example.out").read_text().strip():
    sys.exit("vb/README.md: the output differs from the output of the example")
print("Visual Basic: page example and output match")
PY
echo "Visual Basic: ok"
