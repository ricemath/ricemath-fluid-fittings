# Excel XLL

This page keeps the install and technical text of the XLL. The main page, with every function in plain words, is [docs/excel.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md).

## Status

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed and
not published. Owner decision D55: the add-in is never code-signed.

## Which route

Use the Office.js add-in where available for Excel on the web, Mac and Windows.
Use the XLL for Windows desktop without a web server; native calls can be faster
on large sheets. Both routes use the same names, `FLUIDFITTINGS.<ID>`, so load only
one route at a time to avoid duplicate function names.

## Functions

All arguments and results are scalar, double-precision numbers. Arguments appear
in the order shown. Units below use metres for lengths; fitting loss coefficients
also accept any one consistent length unit. Valve conversions and meter equations
require metres. `1` means dimensionless. Kv and Cv refer to water at 1000 kg/m³.

Each C name below is prefixed with `rm_fluidfittings_`. The XLL calls the f64 C
function with the listed arguments, then output and error-detail pointers; those
pointers are not worksheet arguments. See [the C API](c-api.md) for result units,
input domains and error details, and the [guide index](guide/index.md) for formula
validity ranges. The XLL has no formula of its own.

| Excel name | Arguments (units) | C function (after `rm_fluidfittings_`) |
| --- | --- | --- |
| `FLUIDFITTINGS.CHANGE_K_BASIS` | k1 (1), d1 (m), d2 (m) | `change_k_basis` |
| `FLUIDFITTINGS.PRESSURE_DROP` | k (1), rho (kg/m³), v (m/s) | `pressure_drop` |
| `FLUIDFITTINGS.K_FROM_PRESSURE_DROP` | dp (Pa), rho (kg/m³), v (m/s) | `k_from_pressure_drop` |
| `FLUIDFITTINGS.BEND_ROUNDED` | d (m), rc (m), angle (degrees), fd (1) | `bend_rounded` |
| `FLUIDFITTINGS.CV_TO_KV` | cv (US gal/min) | `cv_to_kv` |
| `FLUIDFITTINGS.KV_TO_CV` | kv (m³/h) | `kv_to_cv` |
| `FLUIDFITTINGS.K_TO_KV` | k (1), d (m) | `k_to_kv` |
| `FLUIDFITTINGS.KV_TO_K` | kv (m³/h), d (m) | `kv_to_k` |
| `FLUIDFITTINGS.K_TO_CV` | k (1), d (m) | `k_to_cv` |
| `FLUIDFITTINGS.CV_TO_K` | cv (US gal/min), d (m) | `cv_to_k` |
| `FLUIDFITTINGS.EXPANSION_SUDDEN` | d1 (m), d2 (m) | `expansion_sudden` |
| `FLUIDFITTINGS.ENTRANCE_SHARP` | none | `entrance_sharp` |
| `FLUIDFITTINGS.EXIT_NORMAL` | none | `exit_normal` |
| `FLUIDFITTINGS.ENTRANCE_ROUNDED` | d (m), rc (m) | `entrance_rounded` |
| `FLUIDFITTINGS.ENTRANCE_ANGLED` | angle (degrees) | `entrance_angled` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED` | d (m), l (m), angle (degrees) | `entrance_beveled` |
| `FLUIDFITTINGS.ENTRANCE_DISTANCE` | d (m), t (m) | `entrance_distance` |
| `FLUIDFITTINGS.CONTRACTION_SUDDEN` | d1 (m), d2 (m) | `contraction_sudden` |
| `FLUIDFITTINGS.CONTRACTION_ROUNDED` | d1 (m), d2 (m), rc (m) | `contraction_rounded` |
| `FLUIDFITTINGS.CONTRACTION_CONICAL` | d1 (m), d2 (m), angle (degrees), fd (1) | `contraction_conical` |
| `FLUIDFITTINGS.DIFFUSER_CONICAL` | d1 (m), d2 (m), angle (degrees), fd (1) | `diffuser_conical` |
| `FLUIDFITTINGS.BEND_MITER` | angle (degrees) | `bend_miter` |
| `FLUIDFITTINGS.ORIFICE_EXPANSIBILITY` | d (m), d_o (m), p1 (Pa), p2 (Pa), kappa (1) | `orifice_expansibility` |
| `FLUIDFITTINGS.ORIFICE_PRESSURE_LOSS` | d (m), d_o (m), c (1), dp (Pa) | `orifice_pressure_loss` |
| `FLUIDFITTINGS.ORIFICE_LOSS_COEFFICIENT` | d (m), d_o (m), c (1) | `orifice_loss_coefficient` |
| `FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT` | d (m), d_o (m), re_d (1) | `isa_1932_nozzle_coefficient` |
| `FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT` | d (m), d_o (m), re_d (1) | `long_radius_nozzle_coefficient` |
| `FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT` | d (m), d_o (m) | `venturi_nozzle_coefficient` |
| `FLUIDFITTINGS.NOZZLE_EXPANSIBILITY` | d (m), d_o (m), p1 (Pa), p2 (Pa), kappa (1) | `nozzle_expansibility` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT` | d (m), d_o (m), re_d (1), taps (code) | `orifice_coefficient` |
| `FLUIDFITTINGS.MASS_FLOW` | meter (code), d (m), d_o (m), dp (Pa), rho (kg/m³), mu (Pa s), epsilon (1) | `mass_flow` |
| `FLUIDFITTINGS.DIFFERENTIAL_PRESSURE` | meter (code), d (m), d_o (m), qm (kg/s), rho (kg/m³), mu (Pa s), epsilon (1) | `differential_pressure` |
| `FLUIDFITTINGS.CONTRACTION_BEVELED` | d1 (m), d2 (m), l (m), angle (degrees) | `contraction_beveled` |
| `FLUIDFITTINGS.DIFFUSER_CURVED` | d1 (m), d2 (m), l (m) | `diffuser_curved` |
| `FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER` | d1 (m), d2 (m), l (m), fd1 (1), fd2 (1) | `diffuser_pipe_reducer` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE` | d (m), d_o (m), l (m), angle (degrees) | `entrance_beveled_orifice` |
| `FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT` | d (m), d_o (m) | `orifice_quarter_circle_coefficient` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT_FROM_LOSS` | d (m), d_o (m), k (1) | `orifice_coefficient_from_loss` |

Enum arguments must be integer codes, not text or fractional numbers:

| Enum | Numbers |
| --- | --- |
| taps | 0: corner; 1: flange; 2: D and D/2 |
| meter | 0: orifice corner; 1: orifice flange; 2: orifice D and D/2; 3: ISA 1932 nozzle; 4: long radius nozzle; 5: venturi nozzle |

Results are dimensionless K for fittings and basis changes; the valve conversion
result is the unit named in the function (Kv: m³/h, Cv: US gal/min, K: dimensionless).
`PRESSURE_DROP`, `DIFFERENTIAL_PRESSURE` and `ORIFICE_PRESSURE_LOSS` return Pa;
`MASS_FLOW` returns kg/s. Discharge coefficients and expansibilities are dimensionless.

## Errors

Invalid numeric inputs, including invalid enum codes, and non-finite results give
`#NUM!`. Other C failures, including failure to converge, give `#VALUE!`.
Excel also applies its own argument conversion before calling the scalar UDFs.
The harness checks the numeric-error mapping without an Excel installation.

## Build

Run from the repository root on a host with Rust, the
`x86_64-pc-windows-gnu` Rust target and `x86_64-w64-mingw32-gcc` installed:

```sh
nice -n 10 tools/gate.sh
```

The gate builds the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-fittings-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-fittings-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links `excel-xll/src/xll.c` against that library and the reported native
libraries with mingw-w64 gcc, producing `target/xll/ricemath_fluidfittings.xll`.
It also builds `target/xll/harness.exe`. Missing cross-build tools or the Rust
target cause these gate steps to print `SKIPPED`; a successful gate with skips
does not verify the XLL. No signing step or certificate is part of the build.

## Install and unblock (owner steps)

1. Copy the XLL to a trusted folder that you control on the Windows computer.
2. For a downloaded file, right-click `ricemath_fluidfittings.xll`, select
   **Properties**, tick **Unblock**, then select **Apply** and **OK**. If Unblock
   is absent, the file may already be unblocked. Do this before adding it to Excel.
3. In 64-bit Excel, select **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Choose the XLL and enable its checkbox.
4. Enter a formula from the example below in a cell. Use the argument separator
   required by your Excel locale.

Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is never
signed (D55); Unblock does not sign it. Follow your organisation's add-in policy;
managed policy may prevent loading it. These are owner installation steps, not
steps performed by the gate.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own interface declarations for
the public Excel C API contract. It is original project text under the repository's
MIT licence. No Microsoft SDK file is in the tree or fetched by the build. These
minimal declarations avoid distributing SDK headers and support only this ABI.
The compile-time size checks pin 8-byte pointers, 2-byte `XCHAR`, a 32-byte
`XLOPER12`, and its type field at offset 24. Registration and callback tests check
the subset used by the add-in. No external reference text is reproduced here.

## Lint and tests

The gate uses gcc with these flags for the XLL and harness:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

It runs clang-tidy with `excel-xll/.clang-tidy` and the mingw include path when
available, and cppcheck with `--platform=win64`, `--std=c11`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1` and
`--inline-suppr`. Lint exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The Wine harness supplies Excel callbacks, checks every registration, compares
UDF result bits with the C API, replays all fixture rows, and checks errors and
enum edge cases. Its document check in `excel-xll/tests/docs.c` requires a table
row for every registered Excel id and compares the following example with actual
exported UDF results. It reports the first differing example line. To rerun after
the gate builds the artifacts, use the same commands from the repository root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-fittings-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidfittings.xll target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is `target/xll/wine`. The DLL overrides disable `mscoree` and
`mshtml`; the harness needs neither component. The full gate must exit zero and
end with `GATE GREEN`.

## Example

Enter the expression before ` = ` as a worksheet formula with a leading `=`.
The harness prints three results from valve, expansion and basis modules with
12 significant digits (`%.12g`), followed by one invalid-input case:

<!-- expected output of the XLL harness example -->
```text
FLUIDFITTINGS.CV_TO_KV(10) = 8.64977655442
FLUIDFITTINGS.EXPANSION_SUDDEN(0.05, 0.1) = 0.5625
FLUIDFITTINGS.PRESSURE_DROP(2, 1000, 3) = 9000
FLUIDFITTINGS.PRESSURE_DROP(-1, 1000, 3) = #NUM!
```
