#!/usr/bin/env bash
# Install the Python source package into a clean virtual environment, with no built C library,
# and run the replay test on it.
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

folder=${1:?folder with the .tar.gz}
results=$(cd "$(dirname "${2:?results file}")" && pwd)/$(basename "$2")
root=$(cd "$(dirname "$0")/../.." && pwd)
archive=$(find "$folder" -maxdepth 1 -name '*.tar.gz' | head -n 1)
test -n "$archive" || { echo "no .tar.gz in $folder" >&2; exit 1; }
archive=$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")
test -s "$results" || { echo "empty results file $results" >&2; exit 1; }

# A temporary folder outside the repository; the operating system cleans it.
work=$(mktemp -d)
unset RICEMATH_FLUID_FITTINGS_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  mkdir "$work/src" "$work/wheels"
  tar -xzf "$archive" -C "$work/src"
  dir=$(find "$work/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)
  (cd "$dir" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheels" pyrmathfluidfittings
fi

cd "$work"
"$py" -I - <<'PY'
import importlib.util
from pathlib import Path

package = Path(importlib.util.find_spec("pyrmathfluidfittings").origin).parent
assert not (package / "_lib").exists(), "the install holds _lib/: the source package must not carry a C library"
import pyrmathfluidfittings._native as native

module = native.module_file()
assert module is not None, "no pyo3 module file"
assert Path(native.LIB._name).resolve() == module.resolve(), (native.LIB._name, str(module))
print("ctypes layer loaded", module)
PY
PYRMATHFLUIDFITTINGS_LAYER=pyo3 RICEMATH_FLUID_FITTINGS_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "sdist install check passed"
