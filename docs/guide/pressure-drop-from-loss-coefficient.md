# Compute pressure drop from a loss coefficient

Compute pressure drop in Pa from a dimensionless pipe loss coefficient K, density in
kg/m³ and velocity in m/s using `pressure_drop`: Δp = K ρ v² / 2.
Use `k_from_pressure_drop` to recover K from a measured pressure loss.

## Compute and recover the loss coefficient

Run this body in a function returning `Result<(), Error>`; it prints the result in Pa.

```rust
    use ricemath_fluid_fittings::{Error, change_k_basis, k_from_pressure_drop, pressure_drop};
    let k = 0.5_f64; // dimensionless, referenced to the original pipe
    let density_kg_m3 = 1000.0;
    let velocity_m_s = 2.0;
    let dp_pa = pressure_drop(k, density_kg_m3, velocity_m_s)?;
    let recovered_k = k_from_pressure_drop(dp_pa, density_kg_m3, velocity_m_s)?;
    let new_k = change_k_basis(k, 0.05, 0.10)?; // old and new diameters, m
    println!("Pressure drop = {dp_pa} Pa; K = {recovered_k}; new basis K = {new_k}");
    assert_eq!(recovered_k, k);
    assert_eq!(pressure_drop(k, density_kg_m3, 0.0), Ok(0.0));
    assert!(matches!(
        k_from_pressure_drop(dp_pa, density_kg_m3, 0.0),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    Ok::<(), Error>(())
```

## Supply inputs in the right units

All inputs must be finite. The [basis spec](../../spec/basis.yaml) defines these domains.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `k`, basis `k1` | Dimensionless | ≥ 0 | `InvalidInput` |
| `dp` for recovering K | Pa | ≥ 0 | `InvalidInput` |
| `rho` | kg/m³ | > 0 | `InvalidInput` |
| `v` | m/s | Any finite value; nonzero to recover K | `InvalidInput` |
| Basis `d1`, `d2` | Same length unit, e.g. m | > 0; either may be larger | `InvalidInput` |

## Handle errors

`InvalidInput { name, reason }` identifies the rejected argument. Correct its units or domain.
`NoValue { reason }` means arithmetic produced a nonfinite result; check magnitudes,
then consider `f64`. Propagate errors with `?`; include a fallback when matching `Error`.

## Check numerical accuracy

[Validation report](../validation-report.json): largest route O errors, in units of
machine epsilon × scale, are observed formula errors, not measurement uncertainties.

| Function | f64 | f32 |
|---|---|---|
| `pressure_drop` | 0.5487 | 0.3958 |
| `k_from_pressure_drop` | 0.8847 | 0.3954 |
| `change_k_basis` | 1.049 | 1.286 |

## Avoid velocity-basis and edge-input mistakes

Use velocity at K's reference diameter. `change_k_basis(k1, d1, d2)` gives
K2 = K1 (d2/d1)⁴ for the same flow and loss; adjust velocity for the new cross-section.
Negative velocity is allowed because it is squared. Zero velocity cannot recover K,
even with zero pressure drop. Supply Pa, not bar, and kg/m³, not g/cm³.
`f32` has less precision and range than `f64`; squaring a large velocity can overflow.

## Related

[Convert Cv or Kv to K](convert-valve-flow-coefficients.md).
[Entrance and exit K](pipe-entrance-and-exit-loss-coefficients.md).
[Expansion and contraction K](expansion-and-contraction-loss-coefficients.md).
