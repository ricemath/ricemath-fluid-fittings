# Compute expansion, contraction and diffuser loss coefficients

Compute dimensionless loss coefficient K for a sudden pipe expansion with Borda-Carnot,
or a contraction or conical diffuser with Rennels and Hudson correlations.
Expansion and diffuser K use inlet velocity; contraction K uses outlet velocity.

## Compute a loss for each diameter change

Run this body in a function returning `Result<(), Error>`; lengths are metres.

```rust
    use ricemath_fluid_fittings::{Error, expansion_sudden, contraction_sudden, diffuser_conical};
    let small_diameter_m = 0.05_f64;
    let large_diameter_m = 0.10;
    let expansion_k = expansion_sudden(small_diameter_m, large_diameter_m)?;
    let contraction_k = contraction_sudden(large_diameter_m, small_diameter_m)?;
    let diffuser_k = diffuser_conical(small_diameter_m, large_diameter_m, 20.0, 0.02)?;
    // Full cone angle in degrees; dimensionless Darcy friction factor supplied by caller.
    println!("Expansion K = {expansion_k}; contraction K = {contraction_k}; diffuser K = {diffuser_k}");
    assert!(contraction_k.is_finite() && diffuser_k.is_finite());
    assert_eq!(expansion_sudden(small_diameter_m, small_diameter_m), Ok(0.0));
    assert!(matches!(expansion_sudden(large_diameter_m, small_diameter_m),
        Err(Error::InvalidInput { name: "d1", .. })));
    Ok::<(), Error>(())
```

Use `contraction_rounded(d1, d2, rc)` for a radius or
`contraction_conical(d1, d2, angle, fd)` for a tapered contraction.

## Supply geometry in consistent units

All inputs must be finite; lengths can use any one common unit.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| Inlet `d1`, outlet `d2` | m, or common length unit | Both > 0; expansion/diffuser d1 ≤ d2; contraction d2 ≤ d1 | `InvalidInput` |
| Rounded contraction `rc` | Same as diameters | 0 ≤ rc ≤ d2 | `InvalidInput` |
| Full cone `angle` | degrees | 0 < angle ≤ 180 | `InvalidInput` |
| Darcy factor `fd` | Dimensionless | ≥ 0 | `InvalidInput` |

## Handle errors

Correct the argument named by `InvalidInput { name, reason }`. `NoValue { reason }`
means a nonfinite result; check magnitudes and consider `f64`. Propagate with `?`;
leave a fallback arm when matching `Error`. Equal diameters give zero loss.

## Check numerical accuracy

[Validation report](../validation-report.json): largest route O errors in units of
machine epsilon × scale (observed formula errors, not measurement uncertainties):

| Function | f64 | f32 |
|---|---|---|
| `expansion_sudden` | 1.138 | 2.608 |
| `contraction_sudden` | 1.437 | 2.272 |
| `contraction_rounded` | 3.895 | 4.689 |
| `contraction_conical` | 1.946 | 2.194 |
| `diffuser_conical` | 2.603 | 2.114 |

## Avoid velocity-basis and edge-input mistakes

Use the small-pipe velocity for these K values. Convert bases before adding K values
from different cross-sections. Supply the full angle in degrees and a Darcy, not Fanning, factor.
The diffuser branches do not join exactly at 20 degrees. Near equal diameters, `f32`
may erase the input difference; `f64` preserves smaller differences.
[PLAN.md](../../PLAN.md#correlations-validity-ranges-and-error-rules) recalls turbulent,
uniform-profile flow for Borda-Carnot and Re above about 1e4 for Rennels correlations.
These validity limits are not checked; source texts were not read and measurement uncertainty is missing.

## Related

[Compute pressure drop or change K basis](pressure-drop-from-loss-coefficient.md).
[Entrance and exit losses](pipe-entrance-and-exit-loss-coefficients.md).
Specs: [expansion](../../spec/expansion.yaml), [contraction](../../spec/contraction.yaml),
[diffuser](../../spec/diffuser.yaml).
