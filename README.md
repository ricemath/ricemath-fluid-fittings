# ricemath-fluid-fittings

Loss coefficients of pipe fittings and the flow equations of differential pressure meters in Rust for `f32`
and `f64`: valve flow coefficients (Kv, Cv) and loss coefficients `K`, the change of the reference diameter,
sudden expansions and contractions, rounded and conical contractions, conical diffusers, pipe entrances and
the exit, rounded and miter bends, and the orifice plates and nozzles of ISO 5167 with the iterative flow
solution. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the valve conversions, the basis functions, the
sudden expansion, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes
the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (a second computation at 100 digits must
agree), against fluids in float64, and by properties (round trips, limits, monotonic runs). The validity
ranges of the correlations are documented, not checked (`PLAN.md`, design point G4).

```rust
use ricemath_fluid_fittings::{cv_to_kv, expansion_sudden};

let kv = cv_to_kv(10.0_f64).unwrap(); // 8.6497...
let k = expansion_sudden(0.05_f64, 0.1).unwrap(); // 0.5625
```

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
