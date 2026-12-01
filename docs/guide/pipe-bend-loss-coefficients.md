# Compute rounded and miter bend loss coefficients

Compute dimensionless pipe bend loss coefficient K for smooth elbows and miter bends with the Rennels and Hudson correlations; angles are in degrees and K uses pipe velocity.

## Compute pressure loss across an elbow

Body for a function returning `Result<(), Error>`:

```rust
    use ricemath_fluid_fittings::{Error, bend_miter, bend_rounded, pressure_drop};
    let diameter_m = 0.10_f64;
    let bend_radius_m = 0.15;
    let bend_angle_deg = 90.0;
    let darcy_factor = 0.02;
    let rounded_k = bend_rounded(diameter_m, bend_radius_m, bend_angle_deg, darcy_factor)?;
    let miter_k = bend_miter(bend_angle_deg)?;
    let dp_pa = pressure_drop(rounded_k, 1000.0, 2.0)?; // kg/m³, m/s
    println!("Rounded K = {rounded_k}; miter K = {miter_k}; elbow loss = {dp_pa} Pa");
    assert!(rounded_k.is_finite() && rounded_k > 0.0);
    assert!(miter_k.is_finite() && miter_k > 0.0);
    assert!(matches!(
        bend_miter(0.0_f64),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    Ok::<(), Error>(())
```

## Supply geometry in consistent units

All inputs must be finite; see [the bend spec](../../spec/bend.yaml).

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Pipe diameter `d` | m, or one common length unit | > 0 | `InvalidInput` |
| Bend radius `rc` | Same as `d` | > 0 | `InvalidInput` |
| Bend `angle` | degrees | 0 < angle ≤ 180 | `InvalidInput` |
| Darcy friction factor `fd` | Dimensionless | ≥ 0 | `InvalidInput` |

The caller supplies `fd` for the rounded bend. The miter function takes only the angle.

## Handle errors

Correct the input named by `InvalidInput { name, reason }`. `NoValue { reason }` means a nonfinite result; check magnitudes and consider `f64`. Propagate with `?` or include a fallback when matching the non-exhaustive `Error` enum.

## Check numerical accuracy

[Validation report](../validation-report.json): largest route O errors in machine epsilon × scale. These are observed formula errors, not measurement uncertainties.

| Function | f64 | f32 |
|---|---|---|
| `bend_rounded` | 1.522 | 1.214 |
| `bend_miter` | 1.887 | 1.256 |

## Avoid angle and friction-factor mistakes

Supply degrees and a Darcy friction factor, not a Fanning factor. Zero angle is rejected; zero Darcy factor is accepted. Use pipe velocity when converting K to pressure loss. All numeric arguments must use the same float type; `f32` can overflow at magnitudes that fit in `f64`.

[PLAN.md](../../PLAN.md#correlations-validity-ranges-and-error-rules) recalls turbulent flow, Re above about 1e4, and `rc/d ≥ 0.5` for rounded bends. These validity limits are not checked. The book was not read and measurement uncertainty is missing.

## Related

[Compute pressure drop and change K basis](pressure-drop-from-loss-coefficient.md).
[Compute diameter-change losses](expansion-and-contraction-loss-coefficients.md).
[Guide index](index.md) maps other pipe-loss questions to functions.
