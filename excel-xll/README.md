# Excel XLL add-in

The XLL supports 64-bit Excel for Windows desktop. See the
[install and function guide](../docs/excel-xll.md) for build instructions,
installation, numeric functions, uncertainty and errors.

| Excel function | Arguments | Result |
| --- | --- | --- |
| `FLUIDFITTINGS.VERSION()` | none | Core library version as text, from `rm_fluidfittings_version`. |

The C harness checks registration and compares the version text with the public
C API on repeated calls. After building the XLL and harness, run this focused test
from the repository root:

```sh
wine target/xll/harness.exe target/xll/ricemath_fluidfittings.xll --version-only
```

The version is build metadata; the numeric replay tables in `tests/data/` have no
version row. The test reads the expected version from the C library rather than
storing a version that would become stale on release.
