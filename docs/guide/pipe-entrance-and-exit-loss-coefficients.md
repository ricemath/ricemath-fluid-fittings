# Compute pipe entrance and exit loss coefficients

Compute dimensionless pipe entrance and exit loss coefficients K with the Rennels
and Hudson correlations and the Idelchik angled entrance correlation.
Each K uses the pipe velocity; `pressure_drop` converts it to Pa.

## Compute losses for an inlet and outlet

Run this body in a function returning `Result<(), Error>`; all lengths here are metres.

```rust
    use ricemath_fluid_fittings::{Error, entrance_rounded, entrance_sharp, exit_normal, pressure_drop};
    let pipe_diameter_m = 0.05_f64;
    let rounding_radius_m = 0.005;
    let inlet_k = entrance_rounded(pipe_diameter_m, rounding_radius_m)?;
    let outlet_k = exit_normal::<f64>();
    let total_dp_pa = pressure_drop(inlet_k + outlet_k, 1000.0, 2.0)?; // kg/m³, m/s
    println!("Entrance K = {inlet_k}; exit K = {outlet_k}; loss = {total_dp_pa} Pa");
    assert!(inlet_k < entrance_sharp::<f64>());
    assert!(matches!(entrance_rounded(pipe_diameter_m, -rounding_radius_m),
        Err(Error::InvalidInput { name: "rc", .. })));
    Ok::<(), Error>(())
```

Use `entrance_sharp` for a sharp edge, `entrance_angled` for an angled inlet,
`entrance_beveled` for a bevel, or `entrance_distance` for a re-entrant entrance.

## Supply geometry in consistent units

All numeric inputs must be finite. See [the entrance spec](../../spec/entrance.yaml).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Pipe `d` | m, or one common length unit | > 0 | `InvalidInput` |
| Rounding `rc`, bevel length `l`, wall thickness `t` | Same as `d` | ≥ 0 | `InvalidInput` |
| `angle` for angled inlet | degrees | 0 < angle ≤ 90 | `InvalidInput` |
| `angle` for beveled inlet | degrees | 0 ≤ angle ≤ 90 | `InvalidInput` |
| Sharp entrance / normal exit | No inputs | Select `f32` or `f64` | Infallible |

## Handle errors

Correct inputs named by `InvalidInput { name, reason }`. `NoValue { reason }` means
a nonfinite result; check magnitudes and consider `f64`. Use `?` to propagate errors;
include a fallback when matching the non-exhaustive `Error` enum.

## Check numerical accuracy

[Validation report](../validation-report.json): largest route O errors in units of
machine epsilon × scale (observed formula errors, not measurement uncertainties):

| Function | f64 | f32 |
|---|---|---|
| `entrance_sharp` | 0.000 | 0.1053 |
| `entrance_rounded` | 4.473 | 3.541 |
| `entrance_angled` | 0.5103 | 0.4930 |
| `entrance_beveled` | 3.386 | 3.471 |
| `entrance_distance` | 1.304 | 0.2762 |
| `exit_normal` | 0.000 | 0.000 |

## Avoid geometry and edge-input mistakes

Angles are degrees. Zero radius or bevel length only approximates the sharp value.
Rounded `rc/d > 1` gives K = 0.03. Re-entrant `t = 0` gives 1.12;
`t/d > 0.05` gives 0.57. `f32` can round nearby geometries to the same inputs.
[PLAN.md](../../PLAN.md#correlations-validity-ranges-and-error-rules) recalls turbulent
flow, Re above about 1e4, for Rennels correlations. This range is not checked;
source books were not read and measurement uncertainty is missing.

## Related

[Compute pressure drop](pressure-drop-from-loss-coefficient.md) using pipe velocity.
[Expansion and contraction losses](expansion-and-contraction-loss-coefficients.md).
[Function index](../../README.md#function-index) lists all entrance signatures.
