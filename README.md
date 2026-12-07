# ricemath-fluid-fittings

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 17:48:41 UTC
Development branch: `dev-001`
Commits main..dev-001: 111
Commits to the 500 close: 389

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 112 | 0 | 0 | 0 |

Last 10 merged tasks:
- None recorded.

In work now:
- None.

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute pipe fitting loss coefficients K, pressure drop (Pa), valve Cv/Kv conversions and ISO 5167 meter mass flow (kg/s) in Rust for engineers and scientists, using Borda-Carnot, Rennels and Hudson, Idelchik and Reader-Harris/Gallagher equations.

## What you can compute

Use the [guide index and question map](docs/guide/index.md) to choose a calculation.

- [Convert valve Cv, Kv and K](docs/guide/convert-valve-flow-coefficients.md).
- [Compute pressure drop from a loss coefficient](docs/guide/pressure-drop-from-loss-coefficient.md).
- [Compute pipe entrance and exit losses](docs/guide/pipe-entrance-and-exit-loss-coefficients.md).
- [Compute expansion, contraction and diffuser losses](docs/guide/expansion-and-contraction-loss-coefficients.md).
- [Compute rounded and miter bend losses](docs/guide/pipe-bend-loss-coefficients.md).
- [Compute ISO 5167 orifice and nozzle flow](docs/guide/iso-5167-orifice-and-nozzle-flow.md).

## Install and compute pressure drop

Version 0.1.0 is ready for owner publication; it is not published and has `publish = false`.
After publication, add this dependency to `[dependencies]` in your Cargo.toml:

```toml
ricemath-fluid-fittings = "0.1.0"
```

For the current checkout, use a path dependency instead:

```toml
ricemath-fluid-fittings = { path = "../ricemath-fluid-fittings-rust" }
```

Set the path to your local checkout. Compute the loss across a sudden pipe expansion using
inlet velocity. This example runs in `tests/doc_examples.rs::readme_quick_start_block_1`;
its body returns `Result<(), Error>` so `?` propagates input errors.

```rust
    use ricemath_fluid_fittings::{Error, expansion_sudden, pressure_drop};
    let inlet_diameter_m = 0.05_f64;
    let outlet_diameter_m = 0.10;
    let density_kg_m3 = 1000.0;
    let inlet_velocity_m_s = 2.0;
    let k = expansion_sudden(inlet_diameter_m, outlet_diameter_m)?;
    let dp_pa = pressure_drop(k, density_kg_m3, inlet_velocity_m_s)?;
    assert!(dp_pa.is_finite() && dp_pa > 0.0);
    assert_eq!(expansion_sudden(0.05_f64, 0.05), Ok(0.0));
    Ok::<(), Error>(())
```

## Function index

All 38 functions re-exported by [the crate root](src/lib.rs) are listed below.
`K`, discharge coefficients, expansibility, Reynolds number and Darcy friction factors are dimensionless.
Fitting lengths can use any one consistent unit; metres work for all functions.
Valve conversions and ISO 5167 meter equations require diameters in metres.
Kv and Cv use water at 1000 kg/m³. Each K uses the velocity basis named in its note.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `change_k_basis` | K (dimensionless) | K1 (dimensionless), d1, d2 (m) | K2 = K1 (d2/d1)^4. |
| `k_from_pressure_drop` | K (dimensionless) | dp (Pa), density (kg/m³), velocity (m/s) | Velocity must be nonzero. |
| `pressure_drop` | Pressure drop (Pa) | K (dimensionless), density (kg/m³), velocity (m/s) | dp = K rho v² / 2. |
| `bend_miter` | K (dimensionless) | Bend angle (degrees) | Rennels and Hudson; pipe velocity basis. |
| `bend_rounded` | K (dimensionless) | Pipe diameter, bend radius (m), bend angle (degrees), Darcy factor (dimensionless) | Rennels and Hudson; pipe velocity basis. |
| `contraction_conical` | K (dimensionless) | Inlet d1, outlet d2 (m), full cone angle (degrees), Darcy factor (dimensionless) | Rennels and Hudson; outlet velocity basis. |
| `contraction_rounded` | K (dimensionless) | Inlet d1, outlet d2, rounding radius (m) | Rennels and Hudson; outlet velocity basis. |
| `contraction_sudden` | K (dimensionless) | Inlet d1, outlet d2 (m) | Rennels and Hudson; outlet velocity basis. |
| `diffuser_conical` | K (dimensionless) | Inlet d1, outlet d2 (m), full cone angle (degrees), Darcy factor (dimensionless) | Rennels and Hudson; inlet velocity basis. |
| `entrance_angled` | K (dimensionless) | Entrance angle (degrees) | Idelchik; pipe velocity basis. |
| `entrance_beveled` | K (dimensionless) | Pipe diameter, bevel length (m), bevel angle (degrees) | Rennels and Hudson; pipe velocity basis. |
| `entrance_distance` | K (dimensionless) | Pipe diameter, wall thickness (m) | Re-entrant entrance; pipe velocity basis. |
| `entrance_rounded` | K (dimensionless) | Pipe diameter, rounding radius (m) | Rennels and Hudson; pipe velocity basis. |
| `entrance_sharp` | K (dimensionless) | None; select f32 or f64 | Sharp-edged entrance; pipe velocity basis; infallible. |
| `exit_normal` | K (dimensionless) | None; select f32 or f64 | Normal pipe exit; pipe velocity basis; infallible. |
| `expansion_sudden` | K (dimensionless) | Inlet d1, outlet d2 (m) | Borda-Carnot; inlet velocity basis. |
| `differential_pressure` | Differential pressure (Pa) | Meter, pipe/bore diameters (m), mass flow (kg/s), density (kg/m³), viscosity (Pa·s), expansibility (dimensionless) | Direct inversion at the flow Reynolds number. |
| `mass_flow` | Mass flow (kg/s) | Meter, pipe/bore diameters (m), dp (Pa), density (kg/m³), viscosity (Pa·s), expansibility (dimensionless) | Fixed point iteration on Reynolds number. |
| `isa_1932_nozzle_coefficient` | Discharge coefficient (dimensionless) | Pipe/bore diameters (m), pipe Reynolds number (dimensionless) | ISO 5167-3; ISA 1932 nozzle. |
| `long_radius_nozzle_coefficient` | Discharge coefficient (dimensionless) | Pipe/bore diameters (m), pipe Reynolds number (dimensionless) | ISO 5167-3; long radius nozzle. |
| `nozzle_expansibility` | Expansibility factor (dimensionless) | Pipe/bore diameters (m), upstream/downstream absolute pressures (Pa), isentropic exponent (dimensionless) | ISO 5167-3; compressible flow correction. |
| `venturi_nozzle_coefficient` | Discharge coefficient (dimensionless) | Pipe/bore diameters (m) | ISO 5167-3; Venturi nozzle. |
| `orifice_coefficient` | Discharge coefficient (dimensionless) | Pipe/bore diameters (m), pipe Reynolds number (dimensionless), taps | ISO 5167-2; Reader-Harris/Gallagher. |
| `orifice_expansibility` | Expansibility factor (dimensionless) | Pipe/bore diameters (m), upstream/downstream absolute pressures (Pa), isentropic exponent (dimensionless) | ISO 5167-2; 2003 equation. |
| `orifice_loss_coefficient` | K (dimensionless) | Pipe/bore diameters (m), discharge coefficient (dimensionless) | Permanent loss; pipe velocity basis. |
| `orifice_pressure_loss` | Permanent pressure loss (Pa) | Pipe/bore diameters (m), discharge coefficient (dimensionless), differential pressure (Pa) | Permanent loss differs from meter differential pressure. |
| `cv_to_k` | K (dimensionless) | Cv (US gal/min at 1 psi), pipe diameter (m) | Pipe velocity basis; exact definitions. |
| `cv_to_kv` | Kv (m³/h at 1 bar) | Cv (US gal/min at 1 psi) | Exact water-flow unit definitions. |
| `k_to_cv` | Cv (US gal/min at 1 psi) | K (dimensionless), pipe diameter (m) | Exact definitions; water density 1000 kg/m³. |
| `k_to_kv` | Kv (m³/h at 1 bar) | K (dimensionless), pipe diameter (m) | Exact definitions; water density 1000 kg/m³. |
| `kv_to_cv` | Cv (US gal/min at 1 psi) | Kv (m³/h at 1 bar) | Exact water-flow unit definitions. |
| `kv_to_k` | K (dimensionless) | Kv (m³/h at 1 bar), pipe diameter (m) | Pipe velocity basis; exact definitions. |
| `contraction_beveled` | K (dimensionless) | Inlet d1, outlet d2, bevel length (m), bevel angle (degrees) | Rennels and Hudson; outlet velocity basis. |
| `diffuser_curved` | K (dimensionless) | Inlet d1, outlet d2, length (m) | Curved-wall expansion; inlet velocity basis. |
| `diffuser_pipe_reducer` | K (dimensionless) | Inlet d1, outlet d2, length (m), Darcy factors fd1, fd2 (dimensionless) | Pipe reducer expansion; inlet velocity basis. |
| `entrance_beveled_orifice` | K (dimensionless) | Pipe diameter, orifice diameter, bevel length (m), bevel angle (degrees) | Beveled entrance to an orifice; pipe velocity basis. |
| `orifice_quarter_circle_coefficient` | Discharge coefficient (dimensionless) | Pipe/bore diameters (m) | Quarter-circle orifice. |
| `orifice_coefficient_from_loss` | Discharge coefficient (dimensionless) | Pipe/bore diameters (m), K (dimensionless) | Inverse of the permanent loss coefficient. |

## Errors and input rules

All functions return `Result<T, Error>` except `entrance_sharp` and `exit_normal`, which return `T`.
`Error` is non-exhaustive; leave a fallback arm when matching it.

- `Error::InvalidInput { name, reason }`: an argument is NaN, infinite or outside the formula domain. Checks follow each function's documented order; `name` identifies the rejected argument.
- `Error::NoValue { reason }`: the computed result is not finite in the selected type.
- `Error::NoConvergence { reason }`: `mass_flow` does not converge within 100 iterations. Meter coefficient errors also propagate to the flow functions.

Diameters must be positive. Expansions require d1 <= d2; contractions require d2 <= d1.
Meters require bore < pipe diameter, except orifice expansibility and permanent-loss functions allow equality.
Flow inputs dp or mass flow, density and dynamic viscosity must be positive; expansibility must be in (0, 1].
Absolute pressures must be positive with downstream <= upstream; the isentropic exponent must exceed 1.
Valve conversion inputs must be positive. Basis-change K and pressure-drop inputs K or dp may be zero;
velocity may be negative, but must be nonzero when recovering K.
Fitting angle and radius rules differ: see [the specs](spec/) and each function's rustdoc.

Correlation validity ranges are documented, **not enforced**. Their source texts were not read;
the recalled ranges and missing measurement uncertainties are recorded in [PLAN.md](PLAN.md).
A valid formula input does not establish compliance with a standard or suitability for a flow regime.
Tees, Crane tables, Darby 3-K and Hooper 2-K tables and Venturi tube constants are outside this release.

The sealed `Float` trait supports `f32` and `f64`; select the type with a suffix such as `0.05_f32`
or, for argument-free functions, `entrance_sharp::<f32>()`. Use one type for every numeric argument.
For `no_std`, set `default-features = false` on the dependency. The crate allocates nothing,
forbids unsafe code and uses `libm` for transcendental math.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 32 functions: 2,905 f64 rows and 2,857 f32 rows, including 445 error rows per type.
Route O uses mpmath at 60 digits; route S independently checks at 100 digits during generation. Route X has 2,068 f64 and 2,034 f32 rows carrying fluids 1.3.1 float64 reference values; f32 rows replay those references in f32.
Route X is partial: exact K/Kv/Cv conversions use definitions that differ from fluids' rounded constant; some other rows also have no X reference. Route P checks properties such as round trips, limits, scaling and monotonicity in Rust tests.
Largest route O errors are 27.98 (f64) and 17.93 (f32) in units of machine epsilon times scale, not percentages; each fixture has its own bound. These compare computations with formulas, not predictions with measurements.
See [validation routes and bounds](PLAN.md#sources-and-validation-routes); no measurement accuracy or speed is claimed.

## C library

The C library `capi/` gives every function to C with the bits of the Rust result, in f64 and f32, also as a no_std static library.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code. It is not published.
See [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `fluidfittings`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` provides a JavaScript wrapper with f64 and f32 calls for Node and browsers.
The package is private and is not published; see [docs/wasm.md](docs/wasm.md) for the build steps and a Node example checked by the gate.

## Python

The package `python/pyrmfluidfittings` calls the C library through `ctypes`, with the bits of the Rust result.
The PyPI package is `pyrmfluidfittings` (`pip install pyrmfluidfittings`, platform wheels); see [docs/python.md](docs/python.md).
The Perl binding `perl/` calls the C library through FFI::Platypus; see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)
## Citations and licence

The [specs](spec/) record every citation as `read: none`. Book, standard and paper locators
are `missing`; fluids locators say reference values only or `missing`. No source text was read.

- Rennels, D. C. and Hudson, H. M., *Pipe Flow: A Practical and Comprehensive Guide* (2012): fitting correlations as recalled.
- Idelchik, I. E., *Handbook of Hydraulic Resistance*: angled entrance as recalled.
- ISO 5167-1:2003, ISO 5167-2:2003 and ISO 5167-3:2003: differential pressure meters, orifice plates and nozzles as recalled.
- Reader-Harris, M. J. and Gallagher, J. E.: orifice discharge coefficient equation as recalled.
- IEC 60534-2-1: named for the Kv definition; exact Kv/Cv and unit definitions are used.
- Borda-Carnot momentum balance, the definition of K and continuity: no source text was read.
- fluids (Caleb Bell), 1.3.1, MIT: public functions called for reference values only; source and docstrings not read.

[PROVENANCE.md](PROVENANCE.md) records permitted sources and the oracle packages mpmath and numpy;
[NOTICE](NOTICE) records third-party use. Crane TP-410 is named as deferred book data, not used tables.
Licence: **MIT OR Apache-2.0**, as declared in Cargo.toml; see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
