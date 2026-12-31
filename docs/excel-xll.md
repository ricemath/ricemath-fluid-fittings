# Excel XLL

This page keeps the install and technical text of the XLL. The main page, with every function in plain words, is [docs/excel.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md).

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed and
not published. The add-in is never code-signed.

### Build

Run from the repository root on a host with Rust, the
`x86_64-pc-windows-gnu` Rust target and `x86_64-w64-mingw32-gcc` installed:

```sh
nice -n 10 tools/gate.sh
```

Build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-fittings-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-fluid-fittings-capi --lib --crate-type staticlib -- --print native-static-libs
```

The build links `excel-xll/src/xll.c` against that library and the reported native
libraries with mingw-w64 gcc, producing `target/xll/ricemath_fluidfittings.xll`.
It also builds `target/xll/harness.exe`. Missing cross-build tools or the Rust
target cause these steps to print `SKIPPED`; a build with skips
does not verify the XLL. No signing step or certificate is part of the build.

### Install and unblock

1. Copy the XLL to a trusted folder that you control on the Windows computer.
2. For a downloaded file, right-click `ricemath_fluidfittings.xll`, select
   **Properties**, tick **Unblock**, then select **Apply** and **OK**. If Unblock
   is absent, the file may already be unblocked. Do this before adding it to Excel.
3. In 64-bit Excel, select **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Choose the XLL and enable its checkbox.
4. Enter a formula from the example below in a cell. Use the argument separator
   required by your Excel locale.

Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is never
signed; Unblock does not sign it. Follow your organisation's add-in policy;
managed policy may prevent loading it. Do these steps by hand on your computer.

## Which route

Use the Office.js add-in where available for Excel on the web, Mac and Windows.
Use the XLL for Windows desktop without a web server; native calls can be faster
on large sheets. Both routes use the same names, `FLUIDFITTINGS.<ID>`, so load only
one route at a time to avoid duplicate function names.

## Functions

`FLUIDFITTINGS.VERSION()` takes no arguments and returns the core library version as text.
All other plain functions take and return scalar, double-precision numbers. Arguments appear
in the order shown. Units below use metres for lengths; fitting loss coefficients
also accept any one consistent length unit. Valve conversions and meter equations
require metres. `1` means dimensionless. Kv and Cv refer to water at 1000 kg/m³.

Each C name below is prefixed with `rm_fluidfittings_`. For numeric functions, the XLL calls
the f64 C function with the listed arguments, then output and error-detail pointers; those
pointers are not worksheet arguments. See [the C API](c-api.md) for result units,
input domains and error details, and the [guide index](guide/index.md) for formula
validity ranges. The XLL has no formula of its own.

| Excel name | Arguments (units) | C function (after `rm_fluidfittings_`) |
| --- | --- | --- |
| `FLUIDFITTINGS.VERSION` | none; returns text | `version` |
| `FLUIDFITTINGS.CHANGE_K_BASIS` | k1 (1), d1 (m), d2 (m) | `change_k_basis` |
| `FLUIDFITTINGS.PRESSURE_DROP` | k (1), rho (kg/m³), v (m/s) | `pressure_drop` |
| `FLUIDFITTINGS.K_FROM_PRESSURE_DROP` | dp (Pa), rho (kg/m³), v (m/s) | `k_from_pressure_drop` |
| `FLUIDFITTINGS.BEND_ROUNDED` | d (m), rc (m), angle (degrees), fd (1) | `bend_rounded` |
| `FLUIDFITTINGS.CV_TO_KV` | cv (US gal/min) | `cv_to_kv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `FLUIDFITTINGS.KV_TO_CV` | kv (m³/h) | `kv_to_cv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `FLUIDFITTINGS.K_TO_KV` | k (1), d (m) | `k_to_kv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `FLUIDFITTINGS.KV_TO_K` | kv (m³/h), d (m) | `kv_to_k` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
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
| `FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT` | d (m), d_o (m), re_d (1) | `isa_1932_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT` | d (m), d_o (m), re_d (1) | `long_radius_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT` | d (m), d_o (m) | `venturi_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
| `FLUIDFITTINGS.NOZZLE_EXPANSIBILITY` | d (m), d_o (m), p1 (Pa), p2 (Pa), kappa (1) | `nozzle_expansibility` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT` | d (m), d_o (m), re_d (1), taps (code) | `orifice_coefficient` |
| `FLUIDFITTINGS.MASS_FLOW` | meter (code), d (m), d_o (m), dp (Pa), rho (kg/m³), mu (Pa s), epsilon (1) | `mass_flow` |
| `FLUIDFITTINGS.DIFFERENTIAL_PRESSURE` | meter (code), d (m), d_o (m), qm (kg/s), rho (kg/m³), mu (Pa s), epsilon (1) | `differential_pressure` |
| `FLUIDFITTINGS.CONTRACTION_BEVELED` | d1 (m), d2 (m), l (m), angle (degrees) | `contraction_beveled` |
| `FLUIDFITTINGS.DIFFUSER_CURVED` | d1 (m), d2 (m), l (m) | `diffuser_curved` |
| `FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER` | d1 (m), d2 (m), l (m), fd1 (1), fd2 (1) | `diffuser_pipe_reducer` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE` | d (m), d_o (m), l (m), angle (degrees) | `entrance_beveled_orifice` |
| `FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT` | d (m), d_o (m) | `orifice_quarter_circle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). |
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

## Uncertainty (optional)

The functions above do not change, and existing formulas do not change. For a measured input, each function that has an input to measure has a second function with `_U` at the end, for example `FLUIDFITTINGS.CHANGE_K_BASIS_U`. The same name cannot work, because a cell holds one number. The arguments are the inputs in the same order, then one standard deviation for each input (not for the integer codes `taps` and `meter`). An empty standard deviation cell counts as 0.

The result is a row of three cells: value, std_dev and note. Enter it as an array formula over three cells in one row. The note is empty or holds the `near_limit` warning with the position of the input. An unavailable output has `#N/A` in the first two cells and the reason in the note cell. A refused call (for example a negative std_dev) gives `#NUM!`; the XLL has no channel for the reason text, so the reason is in the add-in page and the C library.

Plain and uncertain call, side by side:

```text
=FLUIDFITTINGS.CHANGE_K_BASIS(0.5, 0.1, 0.05)
=FLUIDFITTINGS.CHANGE_K_BASIS_U(0.5, 0.1, 0.05, 0, 0.001, 0)
```

The harness compares each `_U` function with `tests/data/uncertain_reference.tsv`. It calls `rm_fluidfittings_<name>_propagate` in `capi/include/ricemath_fluid_fittings_uncertain.h`.

| Function | Arguments | UDF |
|---|---|---|
| `FLUIDFITTINGS.CHANGE_K_BASIS_U` | k1, d1, d2, then k1_sd, d1_sd, d2_sd | `change_k_basis_u` |
| `FLUIDFITTINGS.PRESSURE_DROP_U` | k, rho, v, then k_sd, rho_sd, v_sd | `pressure_drop_u` |
| `FLUIDFITTINGS.K_FROM_PRESSURE_DROP_U` | dp, rho, v, then dp_sd, rho_sd, v_sd | `k_from_pressure_drop_u` |
| `FLUIDFITTINGS.BEND_ROUNDED_U` | d, rc, angle, fd, then d_sd, rc_sd, angle_sd, fd_sd | `bend_rounded_u` |
| `FLUIDFITTINGS.BEND_MITER_U` | angle, then angle_sd | `bend_miter_u` |
| `FLUIDFITTINGS.CONTRACTION_SUDDEN_U` | d1, d2, then d1_sd, d2_sd | `contraction_sudden_u` |
| `FLUIDFITTINGS.CONTRACTION_ROUNDED_U` | d1, d2, rc, then d1_sd, d2_sd, rc_sd | `contraction_rounded_u` |
| `FLUIDFITTINGS.CONTRACTION_CONICAL_U` | d1, d2, angle, fd, then d1_sd, d2_sd, angle_sd, fd_sd | `contraction_conical_u` |
| `FLUIDFITTINGS.CONTRACTION_BEVELED_U` | d1, d2, l, angle, then d1_sd, d2_sd, l_sd, angle_sd | `contraction_beveled_u` |
| `FLUIDFITTINGS.DIFFUSER_CONICAL_U` | d1, d2, angle, fd, then d1_sd, d2_sd, angle_sd, fd_sd | `diffuser_conical_u` |
| `FLUIDFITTINGS.DIFFUSER_CURVED_U` | d1, d2, l, then d1_sd, d2_sd, l_sd | `diffuser_curved_u` |
| `FLUIDFITTINGS.DIFFUSER_PIPE_REDUCER_U` | d1, d2, l, fd1, fd2, then d1_sd, d2_sd, l_sd, fd1_sd, fd2_sd | `diffuser_pipe_reducer_u` |
| `FLUIDFITTINGS.ENTRANCE_ROUNDED_U` | d, rc, then d_sd, rc_sd | `entrance_rounded_u` |
| `FLUIDFITTINGS.ENTRANCE_ANGLED_U` | angle, then angle_sd | `entrance_angled_u` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED_U` | d, l, angle, then d_sd, l_sd, angle_sd | `entrance_beveled_u` |
| `FLUIDFITTINGS.ENTRANCE_BEVELED_ORIFICE_U` | d, d_o, l, angle, then d_sd, d_o_sd, l_sd, angle_sd | `entrance_beveled_orifice_u` |
| `FLUIDFITTINGS.ENTRANCE_DISTANCE_U` | d, t, then d_sd, t_sd | `entrance_distance_u` |
| `FLUIDFITTINGS.EXPANSION_SUDDEN_U` | d1, d2, then d1_sd, d2_sd | `expansion_sudden_u` |
| `FLUIDFITTINGS.ISA_1932_NOZZLE_COEFFICIENT_U` | d, d_o, re_d, then d_sd, d_o_sd, re_d_sd | `isa_1932_nozzle_coefficient_u` |
| `FLUIDFITTINGS.LONG_RADIUS_NOZZLE_COEFFICIENT_U` | d, d_o, re_d, then d_sd, d_o_sd, re_d_sd | `long_radius_nozzle_coefficient_u` |
| `FLUIDFITTINGS.VENTURI_NOZZLE_COEFFICIENT_U` | d, d_o, then d_sd, d_o_sd | `venturi_nozzle_coefficient_u` |
| `FLUIDFITTINGS.NOZZLE_EXPANSIBILITY_U` | d, d_o, p1, p2, kappa, then d_sd, d_o_sd, p1_sd, p2_sd, kappa_sd | `nozzle_expansibility_u` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT_U` | d, d_o, re_d, taps, then d_sd, d_o_sd, re_d_sd | `orifice_coefficient_u` |
| `FLUIDFITTINGS.ORIFICE_EXPANSIBILITY_U` | d, d_o, p1, p2, kappa, then d_sd, d_o_sd, p1_sd, p2_sd, kappa_sd | `orifice_expansibility_u` |
| `FLUIDFITTINGS.ORIFICE_PRESSURE_LOSS_U` | d, d_o, c, dp, then d_sd, d_o_sd, c_sd, dp_sd | `orifice_pressure_loss_u` |
| `FLUIDFITTINGS.ORIFICE_LOSS_COEFFICIENT_U` | d, d_o, c, then d_sd, d_o_sd, c_sd | `orifice_loss_coefficient_u` |
| `FLUIDFITTINGS.ORIFICE_QUARTER_CIRCLE_COEFFICIENT_U` | d, d_o, then d_sd, d_o_sd | `orifice_quarter_circle_coefficient_u` |
| `FLUIDFITTINGS.ORIFICE_COEFFICIENT_FROM_LOSS_U` | d, d_o, k, then d_sd, d_o_sd, k_sd | `orifice_coefficient_from_loss_u` |
| `FLUIDFITTINGS.MASS_FLOW_U` | meter, d, d_o, dp, rho, mu, epsilon, then d_sd, d_o_sd, dp_sd, rho_sd, mu_sd, epsilon_sd | `mass_flow_u` |
| `FLUIDFITTINGS.DIFFERENTIAL_PRESSURE_U` | meter, d, d_o, qm, rho, mu, epsilon, then d_sd, d_o_sd, qm_sd, rho_sd, mu_sd, epsilon_sd | `differential_pressure_u` |
| `FLUIDFITTINGS.CV_TO_KV_U` | cv, then cv_sd | `cv_to_kv_u` |
| `FLUIDFITTINGS.KV_TO_CV_U` | kv, then kv_sd | `kv_to_cv_u` |
| `FLUIDFITTINGS.K_TO_KV_U` | k, d, then k_sd, d_sd | `k_to_kv_u` |
| `FLUIDFITTINGS.KV_TO_K_U` | kv, d, then kv_sd, d_sd | `kv_to_k_u` |
| `FLUIDFITTINGS.K_TO_CV_U` | k, d, then k_sd, d_sd | `k_to_cv_u` |
| `FLUIDFITTINGS.CV_TO_K_U` | cv, d, then cv_sd, d_sd | `cv_to_k_u` |

## Errors

Invalid numeric inputs, including invalid enum codes, and non-finite results give
`#NUM!`. Other C failures, including failure to converge, give `#VALUE!`.
Excel also applies its own argument conversion before calling the scalar UDFs.
The harness checks the numeric-error mapping without an Excel installation.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own interface declarations for
the public Excel C API contract. It is original project text under the repository's
MIT licence. No Microsoft SDK file is in the tree or fetched by the build. These
minimal declarations avoid distributing SDK headers and support only this ABI.
The compile-time size checks pin 8-byte pointers, 2-byte `XCHAR`, a 32-byte
`XLOPER12`, and its type field at offset 24. Registration and callback tests check
the subset used by the add-in. No external reference text is reproduced here.

## Example

Enter the expression before ` = ` as a worksheet formula with a leading `=`.
The harness prints three results from valve, expansion and basis modules with
12 significant digits (`%.12g`), followed by one invalid-input case:

<!-- expected output of the XLL harness example -->
```text
FLUIDFITTINGS.CV_TO_K(10, 0.1) = 2137.00226543
FLUIDFITTINGS.EXPANSION_SUDDEN(0.05, 0.1) = 0.5625
FLUIDFITTINGS.PRESSURE_DROP(2, 1000, 3) = 9000
FLUIDFITTINGS.PRESSURE_DROP(-1, 1000, 3) = #NUM!
```

## Technical notes

### Lint and tests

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
