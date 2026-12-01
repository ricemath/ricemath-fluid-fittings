# Convert valve Cv, Kv and K

Convert valve flow coefficients Cv (US gal/min at 1 psi), Kv (m³/h at 1 bar)
and dimensionless loss coefficient K with the crate's exact water-flow definitions.
K refers to velocity in the pipe of diameter `d`; the water density definition is 1000 kg/m³.

## Convert a data sheet value

Run this body in a function returning `Result<(), Error>`; `?` propagates errors.

```rust
    use ricemath_fluid_fittings::{Error, cv_to_kv, k_to_cv, kv_to_k};
    let cv = 10.0_f64; // US gal/min at 1 psi
    let diameter_m = 0.05; // pipe inner diameter, m
    let kv = cv_to_kv(cv)?;
    let k = kv_to_k(kv, diameter_m)?;
    let recovered_cv = k_to_cv(k, diameter_m)?;
    println!("Kv = {kv} m³/h at 1 bar; K = {k}; Cv = {recovered_cv}");
    assert!((recovered_cv - cv).abs() <= 16.0 * f64::EPSILON * cv);
    assert!(matches!(cv_to_kv(0.0_f64), Err(Error::InvalidInput { .. })));
    Ok::<(), Error>(())
```

Use `kv_to_cv` for Kv to Cv, `cv_to_k` for Cv to K, and `k_to_kv` for K to Kv.

## Supply inputs in the right units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `cv` | US gal/min at 1 psi | Finite, > 0 | `InvalidInput` |
| `kv` | m³/h at 1 bar | Finite, > 0 | `InvalidInput` |
| `k` | Dimensionless | Finite, > 0 | `InvalidInput` |
| `d` | m | Finite, > 0 | `InvalidInput` |

## Handle errors

`InvalidInput { name, reason }` identifies the bad input; correct it before retrying.
`NoValue { reason }` means a nonfinite result; check magnitudes and consider `f64`.
Propagate with `?` as above. `Error` is non-exhaustive: include a fallback when matching.

## Check numerical accuracy

[Validation report](../validation-report.json): largest route O errors in units of
machine epsilon × scale, for f64 / f32, are:

| Function | f64 | f32 |
|---|---|---|
| `cv_to_kv` | 0.000 | 0.3187 |
| `kv_to_cv` | 0.000 | 0.2268 |
| `k_to_kv` | 0.9769 | 1.376 |
| `kv_to_k` | 2.502 | 1.931 |
| `k_to_cv` | 1.418 | 1.264 |
| `cv_to_k` | 2.470 | 2.823 |

These are observed formula errors, not measurement uncertainties or universal bounds.

## Avoid unit and edge-input mistakes

Do not enter millimetres for `d`, L/min for Kv, or Imperial gallons for Cv.
Zero is rejected even for a closed valve. All arguments must use the same float type.
`f32` can overflow at magnitudes that fit in `f64`; intermediate arithmetic also matters.
The exact K conversions differ by about 0.07 percent from the rounded handbook form;
these four functions have no route X comparison. See [the spec](../../spec/valve.yaml).

## Related

[Compute pressure drop](pressure-drop-from-loss-coefficient.md) from the resulting K.
[Change its velocity basis](../../src/basis.rs) with `change_k_basis`.
[Function index](../../README.md#function-index) lists all conversion directions.
