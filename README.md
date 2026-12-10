# ricemath-fluid-fittings

This crate calculates pipe fitting loss coefficients K and pressure drop (Pa).
It also converts valve Cv and Kv values, and calculates ISO 5167 meter mass flow (kg/s).
It is for engineers and scientists who write Rust.
It uses the Borda-Carnot, Rennels and Hudson, Idelchik and Reader-Harris/Gallagher equations.

- `no_std` support, with no allocation.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Each function works with `f32` and `f64`.
- The same bits on every platform: all transcendental math uses `libm`.
- One dependency only: `libm`.

## Install

```sh
cargo add ricemath-fluid-fittings
```

Or add this line to `[dependencies]` in your Cargo.toml:

```toml
ricemath-fluid-fittings = "0.1"
```

For `no_std`, set `default-features = false` on the dependency.

## Example

Calculate the loss across a sudden pipe expansion with the inlet velocity.
The body returns `Result<(), Error>`, so `?` sends input errors to the caller.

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

## What you can calculate

Use the [guide index and question map](docs/guide/index.md) to choose a calculation.

- [Convert valve Cv, Kv and K](docs/guide/convert-valve-flow-coefficients.md).
- [Calculate pressure drop from a loss coefficient](docs/guide/pressure-drop-from-loss-coefficient.md).
- [Calculate pipe entrance and exit losses](docs/guide/pipe-entrance-and-exit-loss-coefficients.md).
- [Calculate expansion, contraction and diffuser losses](docs/guide/expansion-and-contraction-loss-coefficients.md).
- [Calculate rounded and miter bend losses](docs/guide/pipe-bend-loss-coefficients.md).
- [Calculate ISO 5167 orifice and nozzle flow](docs/guide/iso-5167-orifice-and-nozzle-flow.md).

## Function index

The table shows all 38 functions that [the crate root](src/lib.rs) re-exports.
K, discharge coefficients, expansibility, Reynolds number and Darcy friction factors are dimensionless.
Fitting lengths can use any one consistent unit. Metres work for all functions.
Valve conversions and ISO 5167 meter equations require diameters in metres.
Kv and Cv use water at 1000 kg/m³. Each K uses the velocity basis that its note names.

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

All functions return `Result<T, Error>`. Only `entrance_sharp` and `exit_normal` return `T`.
`Error` is non-exhaustive. Keep a fallback arm when you match it.

- `Error::InvalidInput { name, reason }`: an argument is NaN, infinite or outside the formula domain. Each function checks in its documented order. `name` identifies the rejected argument.
- `Error::NoValue { reason }`: the result is not finite in the selected type.
- `Error::NoConvergence { reason }`: `mass_flow` does not converge in 100 iterations. Meter coefficient errors also go through to the flow functions.

Diameters must be positive. Expansions require d1 <= d2. Contractions require d2 <= d1.
Meters require bore < pipe diameter. Orifice expansibility and permanent-loss functions also accept equality.
Flow inputs dp or mass flow, density and dynamic viscosity must be positive.
Expansibility must be in (0, 1].
Absolute pressures must be positive, with downstream <= upstream. The isentropic exponent must be more than 1.
Valve conversion inputs must be positive. Basis-change K and pressure-drop inputs K or dp can be zero.
Velocity can be negative. It must be nonzero when you recover K.
Fitting angle and radius rules are different for each function: see [the specs](spec/) and the rustdoc of each function.

The crate documents correlation validity ranges but **does not enforce** them.
Their source texts were not read. [PLAN.md](PLAN.md) records the recalled ranges and the missing measurement uncertainties.
A valid formula input does not show compliance with a standard or suitability for a flow regime.
Tees, Crane tables, Darby 3-K and Hooper 2-K tables and Venturi tube constants are not in this release.

## Number types

The sealed `Float` trait supports `f32` and `f64`.
Select the type with a suffix such as `0.05_f32`.
For functions with no argument, use a turbofish such as `entrance_sharp::<f32>()`.
Use one type for all numeric arguments of a call.
The crate allocates nothing, forbids unsafe code and uses `libm` for transcendental math.

## Accuracy and validation

[The validation report](docs/validation-report.json) covers 32 functions: 2,905 f64 rows and 2,857 f32 rows. These include 445 error rows for each type.
Route O uses mpmath at 60 digits. Route S does an independent check at 100 digits during generation.
Route X has 2,068 f64 and 2,034 f32 rows with fluids 1.3.1 float64 reference values. The f32 rows replay those references in f32.
Route X is partial. The exact K/Kv/Cv conversions use definitions that are different from the rounded constant of fluids. Some other rows also have no X reference.
Route P checks properties in Rust tests, for example round trips, limits, scaling and monotonicity.
The largest route O errors are 27.98 (f64) and 17.93 (f32). The unit is machine epsilon times scale, not percent. Each fixture has its own bound.
These values compare calculations with formulas, not predictions with measurements.
See [validation routes and bounds](PLAN.md#sources-and-validation-routes). The crate claims no measurement accuracy and no speed.

## Other languages

### Python

The repository of this crate also contains a binding for Python (package `pyrmathfluidfittings`), with the bits of the Rust result. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library for C (`capi/`), in f64 and f32, also as a `no_std` static library. It uses `unsafe` only at the C boundary. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for Node and browsers (`wasm/`). Status: complete, not yet published. Install it with `npm install @ricemath/fluid-fittings` (Node 22 or later). See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `fluidfittings`, standard library only, `float32` and `float64`). Status: complete, not yet published. Install it with `go get ricemath.com/fluid-fittings@latest`. See https://pkg.go.dev/ricemath.com/fluid-fittings and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, through FFI::Platypus. Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office add-in for Excel that calls the WebAssembly module. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel, as an XLL add-in for 64-bit Excel for Windows desktop. Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through a MEX gateway. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record each citation as `read: none`. Book, standard and paper locators are `missing`.
The fluids locators say "reference values only" or `missing`. No source text was read.

- Rennels, D. C. and Hudson, H. M., *Pipe Flow: A Practical and Comprehensive Guide* (2012): fitting correlations as recalled.
- Idelchik, I. E., *Handbook of Hydraulic Resistance*: angled entrance as recalled.
- ISO 5167-1:2003, ISO 5167-2:2003 and ISO 5167-3:2003: differential pressure meters, orifice plates and nozzles as recalled.
- Reader-Harris, M. J. and Gallagher, J. E.: orifice discharge coefficient equation as recalled.
- IEC 60534-2-1: named for the Kv definition. The crate uses exact Kv/Cv and unit definitions.
- Borda-Carnot momentum balance, the definition of K and continuity: no source text was read.
- fluids (Caleb Bell), 1.3.1, MIT: public functions called for reference values only. Source and docstrings were not read.

[PROVENANCE.md](PROVENANCE.md) records the permitted sources and the oracle packages mpmath and numpy.
[NOTICE](NOTICE) records third-party use. Crane TP-410 is named as deferred book data, not as used tables.
Licence: **MIT OR Apache-2.0**, as Cargo.toml declares. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
