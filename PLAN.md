# PLAN: ricemath-fluid-fittings

Status: all rows of release 0.1 are done (version 0.1.0). The owner publishes
(`docs/release-checklist-0.1.md`). Nothing is published; the crate has `publish = false`.

Plan row: FLUID-2 (`ricemathplan/domains/fluid-fluids-aero.md`). Its note: "Data from books: check which
constants are copyrightable (R4-8)". This seed uses no constant table from a book (section "Scope cuts").

## Scope of release 0.1

Loss coefficients `K` of pipe fittings and the flow equations of differential pressure meters, for `f32`
and `f64`, `no_std`, no allocation, no unsafe code.

| Module | Functions | Row |
|---|---|---|
| `valve` | `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k` | seed |
| `basis` | `change_k_basis`, `pressure_drop`, `k_from_pressure_drop` | seed |
| `expansion` | `expansion_sudden` | seed |
| `entrance` | `entrance_sharp`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_distance`, `exit_normal` | ENTRANCES-AND-EXIT |
| `contraction` | `contraction_sudden`, `contraction_rounded`, `contraction_conical` | CONTRACTIONS-SUDDEN-ROUNDED-CONICAL |
| `diffuser` | `diffuser_conical` | CONICAL-DIFFUSER |
| `bend` | `bend_rounded`, `bend_miter` | BENDS-ROUNDED-AND-MITER |
| `orifice` | `orifice_coefficient`, `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient` | ORIFICE-PLATE-ISO-5167-2 |
| `nozzle` | `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`, `nozzle_expansibility` | NOZZLES-ISO-5167-3 |
| `flow` | `mass_flow`, `differential_pressure` | METER-FLOW-SOLUTION |

`meter` holds the enums `Taps` (`Corner`, `Flange`, `DAndHalfD`) and `Meter` (`Orifice(Taps)`,
`Isa1932Nozzle`, `LongRadiusNozzle`, `VenturiNozzle`). Both are `#[non_exhaustive]`.

## Scope cuts (decisions the owner can change)

1. Tees (converging and diverging, run and branch) are deferred to a later release. The seed author could
   not make each branch case agree with a reference without a book.
2. The Crane TP-410 tables (valve and fitting `K` values, the friction factor `ft` table) are deferred. They
   are book data (R4-8). The Darby 3-K and Hooper 2-K constant tables and the venturi tube constants are
   left out for the same reason.
3. `k_to_kv` and its friends use the exact definitions: Kv is the flow in m^3/h of water (1000 kg/m^3) at
   1 bar, Cv the flow in US gal/min at 1 psi. fluids 1.3.1 uses the rounded handbook form
   `K = 0.0016 D^4 / Kv^2` (D in mm). The two differ by about 0.07 percent, so these four functions have no
   route X rows. `cv_to_kv` and `kv_to_cv` agree with fluids (factor 0.8649776554423018).
4. The stated validity ranges of the correlations are documented, not checked (design point G4).

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`. All transcendental math goes
  through `libm`, so results are the same bits on every platform. Constants are `T::from_f64` of a decimal
  literal.
- G2. `no_std` without the default feature `std`. No allocation. `#![forbid(unsafe_code)]`. Only dependency:
  `libm`.
- G3. Errors: `Error::InvalidInput { name, reason }` (the first bad argument in the order of the signature),
  `Error::NoValue` (the result is not finite in the type) and `Error::NoConvergence` (the meter flow
  iteration). The checks are crate-internal helpers of `src/error.rs`.
- G4. Ranges: the domain of each formula is checked (positive diameters, `d_o <= d`, angles, `p2 <= p1`,
  `kappa`). The validity ranges of the correlations (Reynolds number, beta, diameter) are written in the
  spec and in the doc of each function, and are not checked: the caller decides. Section "Correlations"
  lists them.
- G5. Ratios near 1: `crate::error::ratio` gives `beta = small / large` and `1 - beta = (large - small) /
  large` without cancellation; `Ratio::one_minus_pow(n)` gives `1 - beta^n = (1 - beta)(1 + beta + ... +
  beta^(n-1))`. Each `K` that goes to 0 as beta goes to 1 uses these forms. The fixtures hold rows with
  `1 - beta = 2^-20` and `2^-40` that reject the plain form.
- G6. Valve and basis: exact unit definitions (scope cut 3); `K2 = K1 (d2/d1)^4`; `dp = K rho v^2 / 2`.
- G7. Fittings: the correlations of Rennels and Hudson (entrances, contractions, diffuser, bends) and of
  Idelchik (angled entrance), as recalled by the seed author and checked against fluids 1.3.1 values. The
  stub doc of each module gives the method in the exact order of operations.
- G8. Meters: ISO 5167-2 (orifice, Reader-Harris/Gallagher equation, 2003 expansibility) and ISO 5167-3
  (ISA 1932, long radius and venturi nozzles, nozzle expansibility), as recalled and checked against
  fluids 1.3.1 values. SI units (the equation of the orifice holds the lengths 0.0254 m and 0.07112 m).
- G9. Flow: the mass flow from a differential pressure is a fixed point iteration in the Reynolds number
  (at most 100 steps, stop at `|q_n - q| <= 4 eps q_n`); the differential pressure from a mass flow is
  direct.

## Correlations: validity ranges and error rules

`read: none` for every source: the seed author read no book or standard. A range here is the range as the
author recalls it; check it in the source before use. "Error rule" is the stated error of the correlation
against measurements; no source was read, so it is `missing` in every case. The error of the computation
against the formula is the fixture bound (`k eps |o|`, section "Sources and validation routes").

| Correlation | Validity range (recalled, not checked) | Error rule |
|---|---|---|
| Borda-Carnot sudden expansion | turbulent flow, uniform velocity profile | missing |
| Rennels entrances, contractions, diffuser, bends | turbulent flow (Re above about 1e4); bends `rc/d >= 0.5`; contractions `rc/d2 <= 1` | missing |
| Idelchik angled entrance | `0 < angle <= 90` degrees | missing |
| Reader-Harris/Gallagher (ISO 5167-2) | `50 mm <= D <= 1000 mm`, `d >= 12.5 mm`, `0.1 <= beta <= 0.75`, `Re_D >= 5000` (more for a larger beta) | missing (the standard states an uncertainty of C; not read) |
| ISA 1932 nozzle | `0.3 <= beta <= 0.8`, `2e4 <= Re_D <= 1e7` | missing |
| Long radius nozzle | `0.2 <= beta <= 0.8`, `1e4 <= Re_D <= 1e7` | missing |
| Venturi nozzle | `0.316 <= beta <= 0.775`, `1.5e5 <= Re_D <= 2e6` | missing |
| Expansibility (orifice and nozzle) | `p2/p1 >= 0.75` | missing |

## Sources and validation routes

- Route O: mpmath at 60 digits of the method form (`tools/oracle/formulas.py`), rounded to f64.
- Route S: a second computation at 100 digits (the plain textbook form; for the valve the physical
  definitions; for the flow mpmath `findroot`). The generator stops when O and S differ by more than
  `1e-45 * |o|`.
- Route X: fluids 1.3.1 (MIT) in float64, called through its public functions; its source was not read.
  A value that differs from O by more than `1e-9 |o|` is dropped (for example the plain form of fluids near
  beta = 1).
- Route P: the column `mono` of the fixtures (monotonic groups) and the property tests of each test file
  (round trips, limits, scale).
- The bound of each row: `|y - o| <= k eps |o|` (a row with `o = 0` must give exactly 0). `k` is the
  smallest power of two at least 4 times the largest error of a float mirror of the stated method
  (`tools/oracle/mirror.py`), and at least 16.

## Accuracy table

Largest route O error of each function, from `docs/validation-report.json`, in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `change_k_basis` | 1.05e+00 | 1.29e+00 |
| `pressure_drop` | 5.49e-01 | 3.96e-01 |
| `k_from_pressure_drop` | 8.85e-01 | 3.95e-01 |
| `bend_rounded` | 1.52e+00 | 1.21e+00 |
| `bend_miter` | 1.89e+00 | 1.26e+00 |
| `contraction_sudden` | 1.44e+00 | 2.27e+00 |
| `contraction_rounded` | 3.90e+00 | 4.69e+00 |
| `contraction_conical` | 1.95e+00 | 2.19e+00 |
| `diffuser_conical` | 2.60e+00 | 2.11e+00 |
| `entrance_sharp` | 0.00e+00 | 1.05e-01 |
| `entrance_rounded` | 4.47e+00 | 3.54e+00 |
| `entrance_angled` | 5.10e-01 | 4.93e-01 |
| `entrance_beveled` | 3.39e+00 | 3.47e+00 |
| `entrance_distance` | 1.30e+00 | 2.76e-01 |
| `exit_normal` | 0.00e+00 | 0.00e+00 |
| `expansion_sudden` | 1.14e+00 | 2.61e+00 |
| `mass_flow` | 2.62e+00 | 3.04e+00 |
| `differential_pressure` | 2.80e+01 | 1.79e+01 |
| `isa_1932_nozzle_coefficient` | 5.56e-01 | 5.18e-01 |
| `long_radius_nozzle_coefficient` | 5.33e-01 | 3.73e-01 |
| `venturi_nozzle_coefficient` | 0.00e+00 | 5.00e-01 |
| `nozzle_expansibility` | 1.98e+00 | 1.16e+00 |
| `orifice_coefficient` | 1.67e+00 | 1.58e+00 |
| `orifice_expansibility` | 1.05e+00 | 9.44e-01 |
| `orifice_pressure_loss` | 1.57e+00 | 1.47e+00 |
| `orifice_loss_coefficient` | 3.69e+00 | 1.73e+00 |
| `cv_to_kv` | 0.00e+00 | 3.19e-01 |
| `kv_to_cv` | 0.00e+00 | 2.27e-01 |
| `k_to_kv` | 9.77e-01 | 1.38e+00 |
| `kv_to_k` | 2.50e+00 | 1.93e+00 |
| `k_to_cv` | 1.42e+00 | 1.26e+00 |
| `cv_to_k` | 2.47e+00 | 2.82e+00 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions come from a float mirror of the stated method in the generator, not from the code of the row. If
a row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

Key prefix `FFIT-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, valve, basis, sudden expansion, oracle, fixtures, stubs, specs, gate | - |
| ENTRANCES-AND-EXIT | `entrance`: six functions | - |
| CONTRACTIONS-SUDDEN-ROUNDED-CONICAL | `contraction`: three functions | - |
| CONICAL-DIFFUSER | `diffuser`: `diffuser_conical` | - |
| BENDS-ROUNDED-AND-MITER | `bend`: `bend_rounded`, `bend_miter` | - |
| ORIFICE-PLATE-ISO-5167-2 | `orifice`: four functions | - |
| NOZZLES-ISO-5167-3 | `nozzle`: four functions | - |
| METER-FLOW-SOLUTION | `flow`: `mass_flow`, `differential_pressure` | orifice row, nozzle row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 32 functions in f64 and f32, error details, generated header, C test, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/`, private JavaScript wrapper, type checks, fixture replay with native result bits, `docs/wasm.md` and gate-checked Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/ricemath_fluid_fittings` (ctypes over the C library), fixture replay with equal bits, thread test, `docs/python.md` and checked example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and makes its own test file, so the six
rows without a dependency run in parallel on disjoint files. Only the seed and the report row edit
`src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md` and
`CHANGELOG.md`.

## Not measured or not done in the seed

- Tees and the Crane tables (scope cuts 1 and 2).
- No book or standard was read: every citation is `read: none` with locator `missing`; the validity ranges
  are recalled, and the error rules of the correlations are missing.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses numpy's `exp`, `log`, `pow`, `sin` and `cos`, the crate uses `libm`; the factor 4 covers the
  difference.
- `differential_pressure` has the widest tolerance (`k = 128` in f64, 64 in f32): the coefficient of the
  meter at the Reynolds number of the flow enters squared.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
