# Compute ISO 5167 orifice and nozzle mass flow

Compute mass flow in kg/s from differential pressure in Pa with ISO 5167-1 meter equations, the ISO 5167-2 Reader-Harris/Gallagher orifice correlation. The ISA 1932, long radius and Venturi nozzle meters are withdrawn: `mass_flow` and `differential_pressure` return `Error::NoValue` for them. See [the withdrawn functions](../WITHDRAWN.md).

## Compute flow from a pressure difference

Body for a function returning `Result<(), Error>`:

```rust
    use ricemath_fluid_fittings::{Error, Meter, Taps, differential_pressure, mass_flow};
    let pipe_diameter_m = 0.10_f64;
    let bore_diameter_m = 0.05;
    let dp_pa = 1000.0;
    let density_kg_m3 = 1000.0;
    let viscosity_pa_s = 0.001;
    let epsilon = 1.0; // incompressible liquid
    for meter in [Meter::Orifice(Taps::Corner), Meter::Orifice(Taps::Flange)] {
        let qm = mass_flow(
            meter,
            pipe_diameter_m,
            bore_diameter_m,
            dp_pa,
            density_kg_m3,
            viscosity_pa_s,
            epsilon,
        )?;
        let recovered_dp = differential_pressure(
            meter,
            pipe_diameter_m,
            bore_diameter_m,
            qm,
            density_kg_m3,
            viscosity_pa_s,
            epsilon,
        )?;
        println!("Mass flow = {qm} kg/s; differential pressure = {recovered_dp} Pa");
        assert!(qm.is_finite() && qm > 0.0);
        assert!((recovered_dp - dp_pa).abs() <= 128.0 * f64::EPSILON * dp_pa);
    }
    assert!(matches!(
        mass_flow(
            Meter::Orifice(Taps::Corner),
            pipe_diameter_m,
            pipe_diameter_m,
            dp_pa,
            density_kg_m3,
            viscosity_pa_s,
            epsilon
        ),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    Ok::<(), Error>(())
```

`mass_flow` iterates on pipe Reynolds number because the discharge coefficient depends on flow. `differential_pressure` evaluates pressure directly from a supplied mass flow.
Select `Taps::Corner`, `Taps::Flange` or `Taps::DAndHalfD` for the actual orifice pressure taps.

## Supply inputs in SI units

All numeric inputs must be finite; [the flow spec](../../spec/flow.yaml) defines the solver domain.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Pipe `d`, bore or throat `d_o` | m | 0 < d_o < d | `InvalidInput` |
| Differential pressure `dp` for `mass_flow` | Pa | > 0 | `InvalidInput` |
| Mass flow `qm` for `differential_pressure` | kg/s | > 0 | `InvalidInput` |
| Upstream density `rho` | kg/m³ | > 0 | `InvalidInput` |
| Dynamic viscosity `mu` | Pa·s | > 0 | `InvalidInput` |
| Expansibility `epsilon` | Dimensionless | 0 < epsilon ≤ 1 | `InvalidInput` |

## Select coefficients and gas expansibility

For a discharge coefficient at known pipe Reynolds number, use `orifice_coefficient(d, d_o, re_d, taps)`, `isa_1932_nozzle_coefficient(d, d_o, re_d)`, or `long_radius_nozzle_coefficient(d, d_o, re_d)`. `venturi_nozzle_coefficient(d, d_o)` needs no Reynolds number. These return dimensionless C. The solver selects C itself.

For gas, compute epsilon with `orifice_expansibility(d, d_o, p1, p2, kappa)` or `nozzle_expansibility(d, d_o, p1, p2, kappa)` and pass it to the solver. Supply absolute pressures in Pa with `0 < p2 ≤ p1`. The isentropic exponent `kappa` is dimensionless and finite; the orifice function requires `kappa > 0`, the nozzle function `kappa > 1`. Equal pressures return epsilon = 1, but zero solver differential pressure is rejected. Orifice expansibility allows equal diameters; nozzle expansibility requires `d_o < d`.

For permanent orifice pressure loss, use `orifice_pressure_loss(d, d_o, c, dp)` in Pa or `orifice_loss_coefficient(d, d_o, c)` for dimensionless K on pipe velocity. Both require finite `c > 0` and `0 < d_o ≤ d`; the pressure-loss function accepts finite `dp ≥ 0`.

## Handle errors

Correct the input named by `InvalidInput { name, reason }`. `NoValue { reason }` means a nonfinite result; check magnitudes and consider `f64`. `NoConvergence { reason }` means `mass_flow` exhausted 100 iterations; check inputs and the correlation's regime before retrying. Coefficient errors propagate. Use `?` or match with a fallback arm because `Error`, `Meter` and `Taps` are non-exhaustive.

## Check numerical accuracy

[Validation report](../validation-report.json): largest route O errors in machine epsilon × scale. These are observed formula errors, not measurement uncertainties or standard compliance claims.

| Function | f64 | f32 |
|---|---|---|
| `mass_flow` | 2.618 | 3.044 |
| `differential_pressure` | 27.98 | 17.93 |
| `orifice_coefficient` | 1.668 | 1.579 |
| `orifice_expansibility` | 1.046 | 0.9436 |
| `orifice_pressure_loss` | 1.575 | 1.470 |
| `orifice_loss_coefficient` | 3.691 | 1.734 |
| `isa_1932_nozzle_coefficient` | 0.5559 | 0.5176 |
| `long_radius_nozzle_coefficient` | 0.5330 | 0.3726 |
| `venturi_nozzle_coefficient` | 0.000 | 0.5001 |
| `nozzle_expansibility` | 1.982 | 1.156 |

## Avoid pressure and validity-range mistakes

Meter differential pressure differs from permanent pressure loss. Use absolute upstream and downstream pressures for gas expansibility, not gauge pressures. Supply dynamic viscosity, not kinematic viscosity, and pipe Reynolds number, not throat Reynolds number. A Venturi nozzle is distinct from a Venturi tube; tube constants are outside this release. Nearby diameters or pressures may round to the same `f32` inputs; consider `f64`.

The following ranges are recalled in [PLAN.md](../../PLAN.md#correlations-validity-ranges-and-error-rules), not checked by the API. Source standards were not read; check them before use. Measurement uncertainties are missing. Here beta = d_o/d and Re_D is pipe Reynolds number.

| Correlation | Recalled validity range |
|---|---|
| Reader-Harris/Gallagher, ISO 5167-2 | 50 mm ≤ d ≤ 1000 mm; d_o ≥ 12.5 mm; 0.1 ≤ beta ≤ 0.75; Re_D ≥ 5000, more for large beta |
| ISA 1932, ISO 5167-3 | 0.3 ≤ beta ≤ 0.8; 2e4 ≤ Re_D ≤ 1e7 |
| Long radius, ISO 5167-3 | 0.2 ≤ beta ≤ 0.8; 1e4 ≤ Re_D ≤ 1e7 |
| Venturi nozzle, ISO 5167-3 | 0.316 ≤ beta ≤ 0.775; 1.5e5 ≤ Re_D ≤ 2e6 |
| Orifice and nozzle expansibility | p2/p1 ≥ 0.75 |

## Related

Specs: [orifice](../../spec/orifice.yaml), [nozzle](../../spec/nozzle.yaml), [flow](../../spec/flow.yaml).
[Pressure drop from K](pressure-drop-from-loss-coefficient.md) uses a supplied velocity instead of a meter solver.
[Guide index](index.md) maps flow and fitting questions to pages.
