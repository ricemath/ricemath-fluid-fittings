# Worked examples

These examples show common pipe calculations with consistent SI units.

## pipe expansion

A 50 mm pipe opens into a 100 mm pipe. The coefficient uses velocity in the smaller pipe.

```rust
    use ricemath_fluid_fittings::{Error, expansion_sudden};
    let small_diameter_m = 0.05_f64;
    let large_diameter_m = 0.10;
    let k = expansion_sudden(small_diameter_m, large_diameter_m)?;
    println!("K = {k}");
    assert_eq!(k, 0.5625);
    Ok::<(), Error>(())
```

```python
small_diameter_m = 0.05
large_diameter_m = 0.10
k = (1 - (small_diameter_m / large_diameter_m) ** 2) ** 2
print(f"K = {k}")
```

Printed result: `K = 0.5625`.

This value is the dimensionless loss coefficient for the sudden expansion.

## pressure drop

Water with density 1000 kg/m³ moves at 2 m/s through a fitting with K = 0.5.

```rust
    use ricemath_fluid_fittings::{Error, pressure_drop};
    let k = 0.5_f64;
    let density_kg_m3 = 1000.0;
    let velocity_m_s = 2.0;
    let dp_pa = pressure_drop(k, density_kg_m3, velocity_m_s)?;
    println!("Pressure drop = {dp_pa} Pa");
    assert_eq!(dp_pa, 1000.0);
    Ok::<(), Error>(())
```

```python
k = 0.5
density_kg_m3 = 1000.0
velocity_m_s = 2.0
dp_pa = k * density_kg_m3 * velocity_m_s**2 / 2
print(f"Pressure drop = {dp_pa} Pa")
```

Printed result: `Pressure drop = 1000 Pa`.

The fitting reduces the fluid pressure by 1000 pascals at this velocity.

## sharp pipe entrance

A sharp entrance adds a local loss with the library's dimensionless sharp entrance coefficient.

```rust
    use ricemath_fluid_fittings::entrance_sharp;
    let k = entrance_sharp::<f64>();
    println!("K = {k}");
    assert_eq!(k, 0.57);
```

```python
k = 0.57
print(f"K = {k}")
```

Printed result: `K = 0.57`.

Use this coefficient with the pipe velocity when adding entrance loss to a system calculation.
