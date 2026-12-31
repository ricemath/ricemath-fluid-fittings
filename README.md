# ricemath-fluid-fittings

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

- `no_std` support, with no allocation.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Each function works with `f32` and `f64`.
- The same bits on every platform: all transcendental math uses `libm`.
- Two dependencies: `libm` for elementary functions and `ricemath-core` for shared measured-value types and floating-point support.

The [bibliography](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/bibliography/README.md) names the source of each function.

## Install

```sh
cargo add ricemath-fluid-fittings
```

Or add this line to `[dependencies]` in your Cargo.toml:

```toml
ricemath-fluid-fittings = "0.1"
```

- The crate needs Rust 1.85 or newer (edition 2024).
- It gives the same results on every platform that Rust supports.
- For `no_std`, set `default-features = false` on the dependency.

For batches, turn on the optional `simd` feature. It is off by default:

```toml
ricemath-fluid-fittings = { version = "0.1", features = ["simd"] }
```

The four batch functions are `expansion_sudden_batch`, `change_k_basis_batch`,
`pressure_drop_batch`, and `k_from_pressure_drop_batch`. Each accepts input slices
and an output slice of `Result` values. All slices must have the same length.
With `simd`, ARM64 uses NEON. All other targets, including x86-64, use scalar code: the AVX2 kernels were slower than the plain batch and were removed.
Each result has the same bits as the scalar function for that element.
Errors also match the scalar function. The kernels keep the scalar operation order
and do not use fused multiply-add. Use `batch_kernel()` to check the selected kernel.
See [the measured timings and repeat commands](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/benchmarks.md).

Import the functions that you need:

```rust
use ricemath_fluid_fittings::{Error, expansion_sudden, pressure_drop};
```

The other languages are in the Languages line above. Python (`pip install pyrmathfluidfittings`) and JavaScript (`npm install @ricemath/fluid-fittings`) have packages. Perl is on CPAN: run `cpanm Math::RiceMath::FluidFittings`. See [docs/perl.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) for the C library that it needs. Go, C, MATLAB and Octave, and Excel are in the repository only: build them from a checkout. `go get` does not work yet. The Ada library has its own page: [docs/ada.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md).

## Quick start

This program gets a result. It calculates the loss across a sudden pipe expansion with the inlet velocity.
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

This program shows an error. The inlet pipe is wider than the outlet pipe, so an expansion is not possible.
The function returns `Error::InvalidInput`, and `name` says which argument is wrong.

```rust
    use ricemath_fluid_fittings::{Error, expansion_sudden};
    let result = expansion_sudden(0.10_f64, 0.05);
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "d1", .. })
    ));
```

## Functions

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). These functions give no value: `cv_to_kv`, `isa_1932_nozzle_coefficient`, `k_to_kv`, `kv_to_cv`, `kv_to_k`, `long_radius_nozzle_coefficient`, `orifice_quarter_circle_coefficient`, `venturi_nozzle_coefficient`.

Note: some functions are withdrawn because they lack a clear free source; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

<a id="function-index"></a>

The table lists all 38 functions that [the crate root](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/src/lib.rs) re-exports. Click a name to read its section.
K, discharge coefficients, expansibility, Reynolds number and Darcy friction factors have no unit.
Fitting lengths can use any one consistent unit. Metres work for all functions.
Valve conversions and ISO 5167 meter equations require diameters in metres.
Kv and Cv use water at 1000 kg/m³. Each K uses the velocity basis that its note names.

- [`cv_to_kv`](#cv_to_kv): returns Kv (m³/h at 1 bar); inputs Cv (US gal/min at 1 psi). Exact water-flow unit definitions.
- [`ExactNumber`](#ExactNumber): returns an exact ratio input value or its exactly representable `f64` value.
- [`Fraction`](#Fraction): returns a normalized exact rational number.
- [`kv_to_cv`](#kv_to_cv): returns Cv (US gal/min at 1 psi); inputs Kv (m³/h at 1 bar). Exact water-flow unit definitions.
- [`k_to_kv`](#k_to_kv): returns Kv (m³/h at 1 bar); inputs K (dimensionless), pipe diameter (m). Exact definitions; water density 1000 kg/m³.
- [`kv_to_k`](#kv_to_k): returns K (dimensionless); inputs Kv (m³/h at 1 bar), pipe diameter (m). Pipe velocity basis; exact definitions.
- [`k_to_cv`](#k_to_cv): returns Cv (US gal/min at 1 psi); inputs K (dimensionless), pipe diameter (m). Exact definitions; water density 1000 kg/m³.
- [`cv_to_k`](#cv_to_k): returns K (dimensionless); inputs Cv (US gal/min at 1 psi), pipe diameter (m). Pipe velocity basis; exact definitions.
- [`change_k_basis`](#change_k_basis): returns K (dimensionless); inputs K1 (dimensionless), d1, d2 (m). K2 = K1 (d2/d1)^4.
- [`pressure_drop`](#pressure_drop): returns Pressure drop (Pa); inputs K (dimensionless), density (kg/m³), velocity (m/s). dp = K rho v² / 2.
- [`k_from_pressure_drop`](#k_from_pressure_drop): returns K (dimensionless); inputs dp (Pa), density (kg/m³), velocity (m/s). Velocity must be nonzero.
- [`expansion_sudden`](#expansion_sudden): returns K (dimensionless); inputs Inlet d1, outlet d2 (m). Borda-Carnot; inlet velocity basis.
- [`contraction_sudden`](#contraction_sudden): returns K (dimensionless); inputs Inlet d1, outlet d2 (m). Rennels and Hudson; outlet velocity basis.
- [`contraction_rounded`](#contraction_rounded): returns K (dimensionless); inputs Inlet d1, outlet d2, rounding radius (m). Rennels and Hudson; outlet velocity basis.
- [`contraction_conical`](#contraction_conical): returns K (dimensionless); inputs Inlet d1, outlet d2 (m), full cone angle (degrees), Darcy factor (dimensionless). Rennels and Hudson; outlet velocity basis.
- [`contraction_beveled`](#contraction_beveled): returns K (dimensionless); inputs Inlet d1, outlet d2, bevel length (m), bevel angle (degrees). Rennels and Hudson; outlet velocity basis.
- [`diffuser_conical`](#diffuser_conical): returns K (dimensionless); inputs Inlet d1, outlet d2 (m), full cone angle (degrees), Darcy factor (dimensionless). Rennels and Hudson; inlet velocity basis.
- [`diffuser_curved`](#diffuser_curved): returns K (dimensionless); inputs Inlet d1, outlet d2, length (m). Curved-wall expansion; inlet velocity basis.
- [`diffuser_pipe_reducer`](#diffuser_pipe_reducer): returns K (dimensionless); inputs Inlet d1, outlet d2, length (m), Darcy factors fd1, fd2 (dimensionless). Pipe reducer expansion; inlet velocity basis.
- [`entrance_sharp`](#entrance_sharp): returns K (dimensionless); inputs None; select f32 or f64. Sharp-edged entrance; pipe velocity basis; infallible.
- [`entrance_rounded`](#entrance_rounded): returns K (dimensionless); inputs Pipe diameter, rounding radius (m). Rennels and Hudson; pipe velocity basis.
- [`entrance_angled`](#entrance_angled): returns K (dimensionless); inputs Entrance angle (degrees). Idelchik; pipe velocity basis.
- [`entrance_beveled`](#entrance_beveled): returns K (dimensionless); inputs Pipe diameter, bevel length (m), bevel angle (degrees). Rennels and Hudson; pipe velocity basis.
- [`entrance_beveled_orifice`](#entrance_beveled_orifice): returns K (dimensionless); inputs Pipe diameter, orifice diameter, bevel length (m), bevel angle (degrees). Beveled entrance to an orifice; pipe velocity basis.
- [`entrance_distance`](#entrance_distance): returns K (dimensionless); inputs Pipe diameter, wall thickness (m). Re-entrant entrance; pipe velocity basis.
- [`exit_normal`](#exit_normal): returns K (dimensionless); inputs None; select f32 or f64. Normal pipe exit; pipe velocity basis; infallible.
- [`bend_rounded`](#bend_rounded): returns K (dimensionless); inputs Pipe diameter, bend radius (m), bend angle (degrees), Darcy factor (dimensionless). Rennels and Hudson; pipe velocity basis.
- [`bend_miter`](#bend_miter): returns K (dimensionless); inputs Bend angle (degrees). Rennels and Hudson; pipe velocity basis.
- [`orifice_coefficient`](#orifice_coefficient): returns Discharge coefficient (dimensionless); inputs Pipe/bore diameters (m), pipe Reynolds number (dimensionless), taps. ISO 5167-2; Reader-Harris/Gallagher.
- [`orifice_expansibility`](#orifice_expansibility): returns Expansibility factor (dimensionless); inputs Pipe/bore diameters (m), upstream/downstream absolute pressures (Pa), isentropic exponent (dimensionless). ISO 5167-2; 2003 equation.
- [`orifice_pressure_loss`](#orifice_pressure_loss): returns Permanent pressure loss (Pa); inputs Pipe/bore diameters (m), discharge coefficient (dimensionless), differential pressure (Pa). Permanent loss differs from meter differential pressure.
- [`orifice_loss_coefficient`](#orifice_loss_coefficient): returns K (dimensionless); inputs Pipe/bore diameters (m), discharge coefficient (dimensionless). Permanent loss; pipe velocity basis.
- [`orifice_quarter_circle_coefficient`](#orifice_quarter_circle_coefficient): returns Discharge coefficient (dimensionless); inputs Pipe/bore diameters (m). Quarter-circle orifice.
- [`orifice_coefficient_from_loss`](#orifice_coefficient_from_loss): returns Discharge coefficient (dimensionless); inputs Pipe/bore diameters (m), K (dimensionless). Inverse of the permanent loss coefficient.
- [`isa_1932_nozzle_coefficient`](#isa_1932_nozzle_coefficient): returns Discharge coefficient (dimensionless); inputs Pipe/bore diameters (m), pipe Reynolds number (dimensionless). ISO 5167-3; ISA 1932 nozzle.
- [`long_radius_nozzle_coefficient`](#long_radius_nozzle_coefficient): returns Discharge coefficient (dimensionless); inputs Pipe/bore diameters (m), pipe Reynolds number (dimensionless). ISO 5167-3; long radius nozzle.
- [`venturi_nozzle_coefficient`](#venturi_nozzle_coefficient): returns Discharge coefficient (dimensionless); inputs Pipe/bore diameters (m). ISO 5167-3; Venturi nozzle.
- [`nozzle_expansibility`](#nozzle_expansibility): returns Expansibility factor (dimensionless); inputs Pipe/bore diameters (m), upstream/downstream absolute pressures (Pa), isentropic exponent (dimensionless). ISO 5167-3; compressible flow correction.
- [`mass_flow`](#mass_flow): returns Mass flow (kg/s); inputs Meter, pipe/bore diameters (m), dp (Pa), density (kg/m³), viscosity (Pa·s), expansibility (dimensionless). Fixed point iteration on Reynolds number.
- [`differential_pressure`](#differential_pressure): returns Differential pressure (Pa); inputs Meter, pipe/bore diameters (m), mass flow (kg/s), density (kg/m³), viscosity (Pa·s), expansibility (dimensionless). Direct inversion at the flow Reynolds number.

Task guides:

- [Worked examples](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/examples.md).

- [Convert valve Cv, Kv and K](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/convert-valve-flow-coefficients.md).
- [Calculate pressure drop from a loss coefficient](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/pressure-drop-from-loss-coefficient.md).
- [Calculate pipe entrance and exit losses](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/pipe-entrance-and-exit-loss-coefficients.md).
- [Calculate expansion, contraction and diffuser losses](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/expansion-and-contraction-loss-coefficients.md).
- [Calculate rounded and miter bend losses](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/pipe-bend-loss-coefficients.md).
- [Calculate ISO 5167 orifice and nozzle flow](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/iso-5167-orifice-and-nozzle-flow.md).
- [Guide index and question map](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/index.md).

Each example below prints the result with `{:?}`. The printed text is the real output of the call.

### `cv_to_kv`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn cv_to_kv<T: Float>(cv: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `cv` (`T`, unit US gallons per minute at 1 psi): US flow coefficient. Limits: more than 0.

- **Result:** `Result<T, Error>`. The metric flow coefficient Kv, in cubic metres per hour at 1 bar.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::cv_to_kv;
  println!("{:?}", cv_to_kv(10.0_f64));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** Multiplies by a fixed unit factor.

### `kv_to_cv`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn kv_to_cv<T: Float>(kv: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `kv` (`T`, unit cubic metres per hour at 1 bar): metric flow coefficient. Limits: more than 0.

- **Result:** `Result<T, Error>`. The US flow coefficient Cv.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::kv_to_cv;
  println!("{:?}", kv_to_cv(8.0_f64));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** Divides by the same fixed unit factor.

### `k_to_kv`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn k_to_kv<T: Float>(k: T, d: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `k` (`T`, no unit): loss coefficient. Limits: more than 0.
  - `d` (`T`, unit metres): inside diameter of the pipe. Limits: more than 0.

- **Result:** `Result<T, Error>`. The metric flow coefficient Kv.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::k_to_kv;
  println!("{:?}", k_to_kv(2.0_f64, 0.05));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kv_to_k`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn kv_to_k<T: Float>(kv: T, d: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `kv` (`T`, unit cubic metres per hour at 1 bar): metric flow coefficient. Limits: more than 0.
  - `d` (`T`, unit metres): inside diameter of the pipe. Limits: more than 0.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::kv_to_k;
  println!("{:?}", kv_to_k(50.0_f64, 0.05));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `k_to_cv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn k_to_cv<T: Float>(k: T, d: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `k` (`T`, no unit): loss coefficient. Limits: more than 0.
  - `d` (`T`, unit metres): inside diameter of the pipe. Limits: more than 0.

- **Result:** `Result<T, Error>`. The US flow coefficient Cv.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::k_to_cv;
  println!("{:?}", k_to_cv(2.0_f64, 0.05));
  ```

  ```text
  Ok(81.71983895887521)
  ```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `cv_to_k`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn cv_to_k<T: Float>(cv: T, d: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `cv` (`T`, unit US gallons per minute at 1 psi): US flow coefficient. Limits: more than 0.
  - `d` (`T`, unit metres): inside diameter of the pipe. Limits: more than 0.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is not a finite number (NaN or infinity), or it is outside the range above. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::cv_to_k;
  println!("{:?}", cv_to_k(50.0_f64, 0.05));
  ```

  ```text
  Ok(5.342505663571599)
  ```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `change_k_basis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn change_k_basis<T: Float>(k1: T, d1: T, d2: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `k1` (`T`, no unit): loss coefficient for the old pipe. Limits: 0 or more.
  - `d1` (`T`, unit any one length unit): old pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): new pipe diameter. Limits: more than 0.

- **Result:** `Result<T, Error>`. The loss coefficient K for the new pipe (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `k1` is below 0, a diameter is 0 or less, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::change_k_basis;
  println!("{:?}", change_k_basis(0.5_f64, 0.05, 0.10));
  ```

  ```text
  Ok(8.0)
  ```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `pressure_drop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn pressure_drop<T: Float>(k: T, rho: T, v: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `k` (`T`, no unit): loss coefficient. Limits: 0 or more.
  - `rho` (`T`, unit kg/m^3): fluid density. Limits: more than 0.
  - `v` (`T`, unit m/s): fluid speed in the pipe. Limits: any finite number.

- **Result:** `Result<T, Error>`. The pressure drop in pascals (Pa).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `k` is below 0, `rho` is 0 or less, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::pressure_drop;
  println!("{:?}", pressure_drop(0.5_f64, 1000.0, 2.0));
  ```

  ```text
  Ok(1000.0)
  ```

- **Method:** Half of K times density times speed squared.

### `k_from_pressure_drop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn k_from_pressure_drop<T: Float>(
      dp: T,
      rho: T,
      v: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `dp` (`T`, unit Pa): measured pressure drop. Limits: 0 or more.
  - `rho` (`T`, unit kg/m^3): fluid density. Limits: more than 0.
  - `v` (`T`, unit m/s): fluid speed. Limits: not 0.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::k_from_pressure_drop;
  println!("{:?}", k_from_pressure_drop(1000.0_f64, 1000.0, 2.0));
  ```

  ```text
  Ok(0.5)
  ```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `expansion_sudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn expansion_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): small pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): large pipe diameter. Limits: more than 0 and not less than `d1`.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::expansion_sudden;
  println!("{:?}", expansion_sudden(0.05_f64, 0.10));
  ```

  ```text
  Ok(0.5625)
  ```

- **Method:** Borda-Carnot momentum balance.

### `contraction_sudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn contraction_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): large pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): small pipe diameter. Limits: more than 0 and not more than `d1`.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::contraction_sudden;
  println!("{:?}", contraction_sudden(0.10_f64, 0.05));
  ```

  ```text
  Ok(0.4955804784539305)
  ```

- **Method:** A curve fit of the loss against the diameter ratio.

### `contraction_rounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn contraction_rounded<T: Float>(
      d1: T,
      d2: T,
      rc: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): large pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): small pipe diameter. Limits: more than 0 and not more than `d1`.
  - `rc` (`T`, unit same unit): radius of the rounded edge. Limits: from 0 to `d2`.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::contraction_rounded;
  println!("{:?}", contraction_rounded(0.10_f64, 0.05, 0.01));
  ```

  ```text
  Ok(0.08765111454841476)
  ```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `contraction_conical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn contraction_conical<T: Float>(
      d1: T,
      d2: T,
      angle: T,
      fd: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): large pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): small pipe diameter. Limits: more than 0 and not more than `d1`.
  - `angle` (`T`, unit degrees): full angle of the cone. Limits: more than 0 and up to 180.
  - `fd` (`T`, no unit): Darcy friction factor that you give. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::contraction_conical;
  println!("{:?}", contraction_conical(0.10_f64, 0.05, 30.0, 0.02));
  ```

  ```text
  Ok(0.05030027701545374)
  ```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `contraction_beveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn contraction_beveled<T: Float>(
      d1: T,
      d2: T,
      l: T,
      angle: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): large pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): small pipe diameter. Limits: more than 0 and not more than `d1`.
  - `l` (`T`, unit same unit): length of the bevel. Limits: 0 or more.
  - `angle` (`T`, unit degrees): full angle of the bevel. Limits: more than 0 and below 180.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::contraction_beveled;
  println!("{:?}", contraction_beveled(0.10_f64, 0.05, 0.02, 30.0));
  ```

  ```text
  Ok(0.3543126140426358)
  ```

- **Method:** A curve fit that uses the bevel length and angle.

### `diffuser_conical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn diffuser_conical<T: Float>(
      d1: T,
      d2: T,
      angle: T,
      fd: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): small pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): large pipe diameter. Limits: more than 0 and not less than `d1`.
  - `angle` (`T`, unit degrees): full angle of the cone. Limits: more than 0 and up to 180.
  - `fd` (`T`, no unit): Darcy friction factor that you give. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::diffuser_conical;
  println!("{:?}", diffuser_conical(0.05_f64, 0.10, 20.0, 0.02));
  ```

  ```text
  Ok(0.2375025083523531)
  ```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `diffuser_curved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn diffuser_curved<T: Float>(d1: T, d2: T, l: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): small pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): large pipe diameter. Limits: more than 0 and not less than `d1`.
  - `l` (`T`, unit same unit): length of the widening. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::diffuser_curved;
  println!("{:?}", diffuser_curved(0.05_f64, 0.10, 0.2));
  ```

  ```text
  Ok(0.2299781250000002)
  ```

- **Method:** A curve fit against the diameter ratio and the length.

### `diffuser_pipe_reducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn diffuser_pipe_reducer<T: Float>(
      d1: T,
      d2: T,
      l: T,
      fd1: T,
      fd2: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d1` (`T`, unit any one length unit): small pipe diameter. Limits: more than 0.
  - `d2` (`T`, unit same unit): large pipe diameter. Limits: more than `d1`.
  - `l` (`T`, unit same unit): length of the reducer. Limits: more than 0.
  - `fd1` (`T`, no unit): Darcy friction factor at the small end. Limits: 0 or more.
  - `fd2` (`T`, no unit): Darcy friction factor at the large end. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::diffuser_pipe_reducer;
  println!("{:?}", diffuser_pipe_reducer(0.05_f64, 0.10, 0.3, 0.02, 0.02));
  ```

  ```text
  Ok(0.033836390922693124)
  ```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `entrance_sharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn entrance_sharp<T: Float>() -> T
  ```

- **Inputs:**

  None. Choose the type with a turbofish, for example `entrance_sharp::<f64>()`.

- **Result:** `T`. The loss coefficient K (no unit). It is 0.57.
- **Errors:**

  None. This function returns `T` and cannot fail.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::entrance_sharp;
  println!("{:?}", entrance_sharp::<f64>());
  ```

  ```text
  0.57
  ```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `entrance_rounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn entrance_rounded<T: Float>(d: T, rc: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `rc` (`T`, unit same unit): radius of the rounded edge. Limits: 0 or more; a radius larger than `d` gives the value 0.03.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `d` is 0 or less, `rc` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::entrance_rounded;
  println!("{:?}", entrance_rounded(0.05_f64, 0.01));
  ```

  ```text
  Ok(0.11461966865143025)
  ```

- **Method:** A curve fit against the radius divided by the diameter.

### `entrance_angled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn entrance_angled<T: Float>(angle: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `angle` (`T`, unit degrees): angle of the cut. Limits: more than 0 and up to 90.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `angle` is 0 or less, above 90, or not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::entrance_angled;
  println!("{:?}", entrance_angled(45.0_f64));
  ```

  ```text
  Ok(0.8821320343559642)
  ```

- **Method:** A formula that uses the cosine of the angle.

### `entrance_beveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn entrance_beveled<T: Float>(
      d: T,
      l: T,
      angle: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `l` (`T`, unit same unit): length of the bevel. Limits: 0 or more.
  - `angle` (`T`, unit degrees): angle of the bevel. Limits: from 0 to 90.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::entrance_beveled;
  println!("{:?}", entrance_beveled(0.05_f64, 0.01, 30.0));
  ```

  ```text
  Ok(0.3209616552740785)
  ```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `entrance_beveled_orifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn entrance_beveled_orifice<T: Float>(
      d: T,
      d_o: T,
      l: T,
      angle: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): hole diameter. Limits: more than 0 and not more than `d`.
  - `l` (`T`, unit same unit): length of the bevel. Limits: 0 or more.
  - `angle` (`T`, unit degrees): angle of the bevel. Limits: from 0 to 90.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::entrance_beveled_orifice;
  println!("{:?}", entrance_beveled_orifice(0.10_f64, 0.05, 0.01, 30.0));
  ```

  ```text
  Ok(1.6968678407361504)
  ```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `entrance_distance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn entrance_distance<T: Float>(d: T, t: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `t` (`T`, unit same unit): distance that the pipe sticks into the tank. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `d` is 0 or less, `t` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::entrance_distance;
  println!("{:?}", entrance_distance(0.05_f64, 0.005));
  ```

  ```text
  Ok(0.57)
  ```

- **Method:** A curve fit against the distance divided by the diameter.

### `exit_normal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn exit_normal<T: Float>() -> T
  ```

- **Inputs:**

  None. Choose the type with a turbofish, for example `exit_normal::<f64>()`.

- **Result:** `T`. The loss coefficient K (no unit). It is 1.
- **Errors:**

  None. This function returns `T` and cannot fail.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::exit_normal;
  println!("{:?}", exit_normal::<f64>());
  ```

  ```text
  1.0
  ```

- **Method:** Returns the fixed value for an exit into a large space.

### `bend_rounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn bend_rounded<T: Float>(
      d: T,
      rc: T,
      angle: T,
      fd: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `rc` (`T`, unit same unit): radius of the bend. Limits: more than 0.
  - `angle` (`T`, unit degrees): turn angle of the bend. Limits: more than 0 and up to 180.
  - `fd` (`T`, no unit): Darcy friction factor that you give. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::bend_rounded;
  println!("{:?}", bend_rounded(0.10_f64, 0.15, 90.0, 0.02));
  ```

  ```text
  Ok(0.24259188094395132)
  ```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `bend_miter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn bend_miter<T: Float>(angle: T) -> Result<T, Error>
  ```

- **Inputs:**

  - `angle` (`T`, unit degrees): turn angle of the bend. Limits: more than 0 and up to 180.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: `angle` is outside its range or not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::bend_miter;
  println!("{:?}", bend_miter(90.0_f64));
  ```

  ```text
  Ok(1.2020815280171306)
  ```

- **Method:** A curve fit against the angle.

### `orifice_coefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn orifice_coefficient<T: Float>(
      d: T,
      d_o: T,
      re_d: T,
      taps: Taps,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit metres): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit metres): hole diameter. Limits: more than 0 and less than `d`.
  - `re_d` (`T`, no unit): Reynolds number of the pipe flow. Limits: more than 0.
  - `taps` (`Taps`, no unit): where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`).

  Enum `Taps` (non-exhaustive) says where the pressure taps of an orifice plate are:

  - `Taps::Corner`: Corner taps.
  - `Taps::Flange`: Flange taps, 25.4 mm from the plate.
  - `Taps::DAndHalfD`: D and D/2 taps.

- **Result:** `Result<T, Error>`. The discharge coefficient (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::{Taps, orifice_coefficient};
  println!("{:?}", orifice_coefficient(0.10_f64, 0.05, 100000.0, Taps::Corner));
  ```

  ```text
  Ok(0.6068731632649672)
  ```

- **Method:** The orifice discharge coefficient equation of Reader-Harris and Sattary (NSFMW 1996, paper 24, eq. 11a and 11b).

### `orifice_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn orifice_expansibility<T: Float>(
      d: T,
      d_o: T,
      p1: T,
      p2: T,
      kappa: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): hole diameter. Limits: more than 0 and not more than `d`.
  - `p1` (`T`, unit any one pressure unit): pressure before the plate. Limits: more than 0.
  - `p2` (`T`, unit same unit): pressure after the plate. Limits: more than 0 and not more than `p1`.
  - `kappa` (`T`, no unit): isentropic exponent of the gas. Limits: more than 0.

- **Result:** `Result<T, Error>`. The expansibility factor (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::orifice_expansibility;
  println!("{:?}", orifice_expansibility(0.10_f64, 0.05, 200000.0, 190000.0, 1.4));
  ```

  ```text
  Ok(0.9866664787385535)
  ```

- **Method:** The formula of ISO 5167-2.

### `orifice_pressure_loss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn orifice_pressure_loss<T: Float>(
      d: T,
      d_o: T,
      c: T,
      dp: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit metres): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit metres): hole diameter. Limits: more than 0 and not more than `d`.
  - `c` (`T`, no unit): discharge coefficient. Limits: more than 0.
  - `dp` (`T`, unit Pa): measured pressure difference. Limits: 0 or more.

- **Result:** `Result<T, Error>`. The permanent pressure loss in pascals (Pa).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::orifice_pressure_loss;
  println!("{:?}", orifice_pressure_loss(0.10_f64, 0.05, 0.6, 1000.0));
  ```

  ```text
  Ok(734.4653129237533)
  ```

- **Method:** The formula of ISO 5167-2.

### `orifice_loss_coefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn orifice_loss_coefficient<T: Float>(
      d: T,
      d_o: T,
      c: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): hole diameter. Limits: more than 0 and not more than `d`.
  - `c` (`T`, no unit): discharge coefficient. Limits: more than 0.

- **Result:** `Result<T, Error>`. The loss coefficient K (no unit), for the speed in the pipe.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::orifice_loss_coefficient;
  println!("{:?}", orifice_loss_coefficient(0.10_f64, 0.05, 0.6));
  ```

  ```text
  Ok(30.60272137182306)
  ```

- **Method:** The formula of ISO 5167-2.

### `orifice_quarter_circle_coefficient`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn orifice_quarter_circle_coefficient<T: Float>(
      d: T,
      d_o: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit metres): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit metres): hole diameter. Limits: more than 0 and less than `d`.

- **Result:** `Result<T, Error>`. The discharge coefficient (no unit). The function does not check the range of use.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::orifice_quarter_circle_coefficient;
  println!("{:?}", orifice_quarter_circle_coefficient(0.10_f64, 0.05));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `orifice_coefficient_from_loss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn orifice_coefficient_from_loss<T: Float>(
      d: T,
      d_o: T,
      k: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): hole diameter. Limits: more than 0 and less than `d`.
  - `k` (`T`, no unit): loss coefficient. Limits: more than 0.

- **Result:** `Result<T, Error>`. The discharge coefficient (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::orifice_coefficient_from_loss;
  println!("{:?}", orifice_coefficient_from_loss(0.10_f64, 0.05, 5.0));
  ```

  ```text
  Ok(1.258408572364819)
  ```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `isa_1932_nozzle_coefficient`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn isa_1932_nozzle_coefficient<T: Float>(
      d: T,
      d_o: T,
      re_d: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): throat diameter. Limits: more than 0 and not more than `d`.
  - `re_d` (`T`, no unit): Reynolds number of the pipe flow. Limits: more than 0.

- **Result:** `Result<T, Error>`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::isa_1932_nozzle_coefficient;
  println!("{:?}", isa_1932_nozzle_coefficient(0.10_f64, 0.05, 100000.0));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** The equation of ISO 5167-3.

### `long_radius_nozzle_coefficient`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn long_radius_nozzle_coefficient<T: Float>(
      d: T,
      d_o: T,
      re_d: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): throat diameter. Limits: more than 0 and not more than `d`.
  - `re_d` (`T`, no unit): Reynolds number of the pipe flow. Limits: more than 0.

- **Result:** `Result<T, Error>`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::long_radius_nozzle_coefficient;
  println!("{:?}", long_radius_nozzle_coefficient(0.10_f64, 0.05, 100000.0));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** The equation of ISO 5167-3.

### `venturi_nozzle_coefficient`

- **Withdrawn:** this function returns `Error::NoValue` for every input. No clear free source was found for it. See [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn venturi_nozzle_coefficient<T: Float>(
      d: T,
      d_o: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): throat diameter. Limits: more than 0 and less than `d`.

- **Result:** `Result<T, Error>`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::venturi_nozzle_coefficient;
  println!("{:?}", venturi_nozzle_coefficient(0.10_f64, 0.05));
  ```

  ```text
Err(NoValue { reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md" })
  ```

- **Method:** The equation of ISO 5167-3.

### `nozzle_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn nozzle_expansibility<T: Float>(
      d: T,
      d_o: T,
      p1: T,
      p2: T,
      kappa: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`T`, unit any one length unit): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit same unit): throat diameter. Limits: more than 0 and less than `d`.
  - `p1` (`T`, unit any one pressure unit): pressure before the nozzle. Limits: more than 0.
  - `p2` (`T`, unit same unit): pressure after the nozzle. Limits: more than 0 and not more than `p1`.
  - `kappa` (`T`, no unit): isentropic exponent of the gas. Limits: more than 1.

- **Result:** `Result<T, Error>`. The expansibility factor (no unit).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::nozzle_expansibility;
  println!("{:?}", nozzle_expansibility(0.10_f64, 0.05, 200000.0, 190000.0, 1.4));
  ```

  ```text
  Ok(0.970563399218139)
  ```

- **Method:** The formula of ISO 5167-3.

### `mass_flow`

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn mass_flow<T: Float>(
      meter: Meter,
      d: T,
      d_o: T,
      dp: T,
      rho: T,
      mu: T,
      epsilon: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `meter` (`Meter`, no unit): the kind of meter.
  - `d` (`T`, unit metres): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit metres): throat or hole diameter. Limits: more than 0 and less than `d`.
  - `dp` (`T`, unit Pa): measured pressure difference. Limits: more than 0.
  - `rho` (`T`, unit kg/m^3): fluid density before the meter. Limits: more than 0.
  - `mu` (`T`, unit Pa s): dynamic viscosity. Limits: more than 0.
  - `epsilon` (`T`, no unit): expansion factor. Limits: more than 0 and up to 1 (use 1 for a liquid).

  Enum `Meter` (non-exhaustive) says what kind of meter you use:

  - `Meter::Orifice(Taps)`: A square-edged orifice plate (ISO 5167-2) with the given taps.
  - `Meter::Isa1932Nozzle`: An ISA 1932 nozzle (ISO 5167-3).
  - `Meter::LongRadiusNozzle`: A long radius nozzle (ISO 5167-3).
  - `Meter::VenturiNozzle`: A venturi nozzle (ISO 5167-3).

- **Result:** `Result<T, Error>`. The mass flow in kilograms per second (kg/s).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.
  - `Error::NoConvergence { reason }`: the repeated solution did not settle in 100 steps. Check that the inputs are physical.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::{Meter, Taps, mass_flow};
  println!("{:?}", mass_flow(Meter::Orifice(Taps::Corner), 0.10_f64, 0.05, 1000.0, 1000.0, 0.001, 1.0));
  ```

  ```text
  Ok(1.7564017189690169)
  ```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `differential_pressure`

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `T` is `f32` or `f64`.

  ```rust
  pub fn differential_pressure<T: Float>(
      meter: Meter,
      d: T,
      d_o: T,
      qm: T,
      rho: T,
      mu: T,
      epsilon: T,
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `meter` (`Meter`, no unit): the kind of meter.
  - `d` (`T`, unit metres): pipe diameter. Limits: more than 0.
  - `d_o` (`T`, unit metres): throat or hole diameter. Limits: more than 0 and less than `d`.
  - `qm` (`T`, unit kg/s): mass flow. Limits: more than 0.
  - `rho` (`T`, unit kg/m^3): fluid density before the meter. Limits: more than 0.
  - `mu` (`T`, unit Pa s): dynamic viscosity. Limits: more than 0.
  - `epsilon` (`T`, no unit): expansion factor. Limits: more than 0 and up to 1 (use 1 for a liquid).

- **Result:** `Result<T, Error>`. The pressure difference in pascals (Pa).
- **Errors:**

  - `Error::InvalidInput { name, reason }`: An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. Correct the argument that `name` gives.
  - `Error::NoValue { reason }`: the result is not finite in the type you chose. Use less extreme inputs, or use `f64`.

- **Example:**

  ```rust
  use ricemath_fluid_fittings::{Meter, Taps, differential_pressure};
  println!("{:?}", differential_pressure(Meter::Orifice(Taps::Corner), 0.10_f64, 0.05, 3.0, 1000.0, 0.001, 1.0));
  ```

  ```text
  Ok(2942.2726695724587)
  ```

- **Method:** Solves the meter flow equation directly for the pressure difference.

## Errors

All functions return `Result<T, Error>`. Only `entrance_sharp` and `exit_normal` return `T`.
`Error` is non-exhaustive. Keep a fallback arm when you match it.

- `Error::InvalidInput { name, reason }`: an argument is NaN, infinite or outside the formula domain. Each function checks in its documented order. `name` identifies the rejected argument.
- `Error::NoValue { reason }`: the result is not finite in the selected type.
- `Error::NoConvergence { reason }`: `mass_flow` does not converge in 100 iterations. Meter coefficient errors also go through to the flow functions.

Input rules:

- Diameters must be positive. Expansions require d1 <= d2. Contractions require d2 <= d1.
- Meters require bore < pipe diameter. Orifice expansibility and permanent-loss functions also accept equality.
- Flow inputs dp or mass flow, density and dynamic viscosity must be positive.
- Expansibility must be in (0, 1].
- Absolute pressures must be positive, with downstream <= upstream. The isentropic exponent must be more than 1.
- Valve conversion inputs must be positive. Basis-change K and pressure-drop inputs K or dp can be zero.
- Velocity can be negative. It must be nonzero when you recover K.
- Angle and radius rules are different for each function: see the section of the function and its rustdoc.

The crate documents correlation validity ranges but **does not enforce** them.
The source texts of the ranges were not read, so the ranges are as recalled.
A valid input does not show compliance with a standard or suitability for a flow regime.
Tees, Crane tables, Darby 3-K and Hooper 2-K tables and Venturi tube constants are not in this release.

## Number types

The sealed `Float` trait supports `f32` and `f64`.
Select the type with a suffix such as `0.05_f32`.
For functions with no argument, use a turbofish such as `entrance_sharp::<f32>()`.
Use one type for all numeric arguments of a call.
The crate allocates nothing. `libm` supplies transcendental math, and `ricemath-core` supplies shared measured-value types and floating-point support. No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) has a line for each function that has reference rows, for `f64` and for `f32`, with the number of rows, the number of error rows and the largest error.

- What was compared: each result of the crate against a reference value. A Python program computed the reference value at 60 digits (mpmath) and checked it at 100 digits.
- Many rows also have a reference value from the Python package fluids 1.3.1 in float64: 2,068 `f64` rows and 2,034 `f32` rows. The exact K, Kv and Cv conversions differ from the rounded constant of fluids, and some rows have no fluids value.
- Rust tests also check properties, for example round trips, limits, scaling and monotonicity.
- The largest error is 27.98 (`f64`) and 17.93 (`f32`). The unit is machine epsilon times a scale, not percent. Each reference row has its own bound.

These values compare calculations with formulas, not predictions with measurements.
The crate claims no measurement accuracy and no speed.

## Sources

The methods, in plain words:

- Fitting loss coefficients: the correlations of Rennels and Hudson, *Pipe Flow: A Practical and Comprehensive Guide* (2012), and of Idelchik, *Handbook of Hydraulic Resistance* (angled entrance). The sudden expansion uses the Borda-Carnot momentum balance.
- Meters: ISO 5167-1, -2 and -3:2003, with the Reader-Harris/Gallagher equation for orifice plates.
- Valve ratings: the exact definitions of Kv and Cv and their units. IEC 60534-2-1 names the Kv definition.
- Reference values for the tests: the Python packages mpmath and fluids.

The author did not read the books and standards. The crate uses their equations as recalled.
[PROVENANCE.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/PROVENANCE.d/_frame.md) lists each source, what was read, and the table of citations.
[NOTICE](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/NOTICE) records third-party use.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Numbers with an uncertainty (optional)

The type `Measured` is shared by the ricemath libraries. In Rust it is the type of `ricemath_core::measured`, so a measured value of one library goes into a `_u` function of another with no conversion.

You can skip this section. Everything above works with plain numbers, and the plain calls do not change. If your inputs are measurements, the `_u` form of a function takes a value and a standard deviation for each input, in the order of the plain function. The result has the same value as the plain call, and a standard deviation.

```rust
use ricemath_fluid_fittings::basis::pressure_drop_u;
use ricemath_fluid_fittings::uncertain::Measured;
let plain = ricemath_fluid_fittings::pressure_drop(0.5_f64, 1000.0, 2.0)?;
let r = pressure_drop_u(Measured::new(0.5_f64, 0.05)?, Measured::exact(1000.0), Measured::exact(2.0))?;
assert_eq!(r.value, plain);
```

Read [numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and correlated inputs.

Plain functions named `name` use `f64` by default; generic functions also accept `f32` directly. A generated `name_f32` form takes `f32`, calculates in `f64`, and rounds the result once. A `name_u` form takes measured numbers. A `name_ratio` form takes integers and exact ratios. Its result is exact when the list in `docs/number-forms.tsv` gives a formula; otherwise it rounds the ratios once to `f64`. An integer that `f64` cannot hold is an error. For example, `pressure_drop(0.5_f64, 1000.0, 2.0)` gives `1000.0`; `pressure_drop(0.5_f32, 1000.0, 2.0)` gives `1000.0_f32`; `pressure_drop_u(Measured::exact(0.5), Measured::exact(1000.0), Measured::exact(2.0))` gives a value of `1000.0` with standard deviation `0.0`; and `pressure_drop_ratio((1, 2), 1000_i64, 2_i64)` gives `1000.0`.
## Release notes

Newest first. These notes list what a Rust user can see. Read the [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). These functions give no value: `orifice_quarter_circle_coefficient`.

- The repository has six functions that crates.io 0.1.1 does not have: `contraction_beveled`, `diffuser_curved`, `diffuser_pipe_reducer`, `entrance_beveled_orifice`, `orifice_quarter_circle_coefficient` and `orifice_coefficient_from_loss`.
- Plain-language pages for the library and for every function.

### 0.1.1 (2026-12-08)

- Crate `ricemath-fluid-fittings` 0.1.1 on crates.io.

### 0.1.0 (2026-12-08)

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). These functions give no value: `cv_to_kv`, `isa_1932_nozzle_coefficient`, `k_to_kv`, `kv_to_cv`, `kv_to_k`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`.

First release of the crate on crates.io. It has 32 functions, each for `f32` and `f64`.

- Valve ratings: `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`.
- Pressure drop and pipe size: `change_k_basis`, `pressure_drop`, `k_from_pressure_drop`.
- Changes of pipe size: `expansion_sudden`, `contraction_sudden`, `contraction_rounded`, `contraction_conical`, `diffuser_conical`.
- Entrances and exits: `entrance_sharp`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_distance`, `exit_normal`.
- Bends: `bend_rounded`, `bend_miter`.
- Orifice plates: `orifice_coefficient`, `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient`.
- Nozzles: `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`, `nozzle_expansibility`.
- Flow through a meter: `mass_flow`, `differential_pressure`.
- Every function checks its inputs and returns an error for a value that is out of range.
- The file `docs/validation-report.json` gives the largest error of each function for `f64` and `f32`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
