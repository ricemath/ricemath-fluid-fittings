# ricemath-fluid-fittings

Loss coefficients of pipe fittings and the flow equations of differential pressure meters in Rust for `f32`
and `f64`: valve flow coefficients (Kv, Cv) and loss coefficients `K`, the change of the reference diameter,
sudden expansions and contractions, rounded and conical contractions, conical diffusers, pipe entrances and
the exit, rounded and miter bends, and the orifice plates and nozzles of ISO 5167 with the iterative flow
solution. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: release 0.1 ready for the owner; nothing published

All rows of release 0.1 are done: 32 functions with fixtures, specs and a validation report. Release 0.1 is
ready for the owner to publish (`docs/release-checklist-0.1.md`). Nothing is on crates.io yet; the crate
has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (a second computation at 100 digits must
agree), against fluids in float64, and by properties (round trips, limits, monotonic runs). The validity
ranges of the correlations are documented, not checked (`PLAN.md`, design point G4).

```rust
use ricemath_fluid_fittings::{cv_to_kv, expansion_sudden, orifice_coefficient, Taps};

let kv = cv_to_kv(10.0_f64).unwrap(); // 8.6497...
let k = expansion_sudden(0.05_f64, 0.1).unwrap(); // 0.5625
let c = orifice_coefficient(0.1_f64, 0.05, 1.0e5, Taps::Flange).unwrap(); // about 0.6
```

## Functions

32 public functions. `K` is a loss coefficient. The domains are the ranges of the inputs and the stated
ranges of the correlations as recalled; they are documented, not checked (`PLAN.md`, G4). The errors are
the largest route O error of `docs/validation-report.json`, in units of `eps * scale` (`eps` of the type).

| Function | Gives | Domain (documented, not checked) | Method | Max route O error f64 | f32 |
|---|---|---|---|---|---|
| `change_k_basis` | K moved to another reference diameter | inputs finite, >= 0 (d, rho > 0; v != 0 in `k_from_pressure_drop`) | K (d2/d1)^4; dp = K rho v^2/2 | 1.05e+00 | 1.29e+00 |
| `pressure_drop` | pressure drop of K at a velocity | inputs finite, >= 0 (d, rho > 0; v != 0 in `k_from_pressure_drop`) | K (d2/d1)^4; dp = K rho v^2/2 | 5.49e-01 | 3.96e-01 |
| `k_from_pressure_drop` | K from a pressure drop and velocity | inputs finite, >= 0 (d, rho > 0; v != 0 in `k_from_pressure_drop`) | K (d2/d1)^4; dp = K rho v^2/2 | 8.85e-01 | 3.95e-01 |
| `bend_rounded` | K of a smooth bend | d, rc > 0; 0 < angle <= 180; fd >= 0 | smooth and miter bend correlations | 1.52e+00 | 1.21e+00 |
| `bend_miter` | K of a miter bend | d, rc > 0; 0 < angle <= 180; fd >= 0 | smooth and miter bend correlations | 1.89e+00 | 1.26e+00 |
| `contraction_sudden` | K of a sudden contraction | d2 <= d1; 0 <= rc/d2 <= 1; 0 < angle <= 180 | sudden, rounded and conical correlations | 1.44e+00 | 2.27e+00 |
| `contraction_rounded` | K of a rounded contraction | d2 <= d1; 0 <= rc/d2 <= 1; 0 < angle <= 180 | sudden, rounded and conical correlations | 3.90e+00 | 4.69e+00 |
| `contraction_conical` | K of a conical contraction | d2 <= d1; 0 <= rc/d2 <= 1; 0 < angle <= 180 | sudden, rounded and conical correlations | 1.95e+00 | 2.19e+00 |
| `diffuser_conical` | K of a conical diffuser | d1 <= d2; 0 < angle <= 180; fd >= 0 | conical correlation, two angle branches | 2.60e+00 | 2.11e+00 |
| `entrance_sharp` | K of a sharp entrance | d > 0; rc, l, t >= 0; angle <= 90 | Rennels and Idelchik correlations; fixed values | 0.00e+00 | 1.05e-01 |
| `entrance_rounded` | K of a rounded entrance | d > 0; rc, l, t >= 0; angle <= 90 | Rennels and Idelchik correlations; fixed values | 4.47e+00 | 3.54e+00 |
| `entrance_angled` | K of an angled entrance | d > 0; rc, l, t >= 0; angle <= 90 | Rennels and Idelchik correlations; fixed values | 5.10e-01 | 4.93e-01 |
| `entrance_beveled` | K of a beveled entrance | d > 0; rc, l, t >= 0; angle <= 90 | Rennels and Idelchik correlations; fixed values | 3.39e+00 | 3.47e+00 |
| `entrance_distance` | K of a re-entrant entrance at a distance | d > 0; rc, l, t >= 0; angle <= 90 | Rennels and Idelchik correlations; fixed values | 1.30e+00 | 2.76e-01 |
| `exit_normal` | K of the pipe exit | d > 0; rc, l, t >= 0; angle <= 90 | Rennels and Idelchik correlations; fixed values | 0.00e+00 | 0.00e+00 |
| `expansion_sudden` | K of a sudden expansion | 0 < d1 <= d2 | Borda-Carnot momentum balance | 1.14e+00 | 2.61e+00 |
| `mass_flow` | meter mass flow from dp | d_o < d; dp, qm, rho, mu > 0; 0 < epsilon <= 1 | fixed point iteration on Re | 2.62e+00 | 3.04e+00 |
| `differential_pressure` | meter dp from mass flow | d_o < d; dp, qm, rho, mu > 0; 0 < epsilon <= 1 | fixed point iteration on Re | 2.80e+01 | 1.79e+01 |
| `isa_1932_nozzle_coefficient` | discharge coefficient, ISA 1932 nozzle | d_o < d; p2 <= p1; recalled: beta 0.2 to 0.8 (differs by nozzle), p2/p1 >= 0.75 | ISO 5167-3 equations | 5.56e-01 | 5.18e-01 |
| `long_radius_nozzle_coefficient` | discharge coefficient, long radius nozzle | d_o < d; p2 <= p1; recalled: beta 0.2 to 0.8 (differs by nozzle), p2/p1 >= 0.75 | ISO 5167-3 equations | 5.33e-01 | 3.73e-01 |
| `venturi_nozzle_coefficient` | discharge coefficient, venturi nozzle | d_o < d; p2 <= p1; recalled: beta 0.2 to 0.8 (differs by nozzle), p2/p1 >= 0.75 | ISO 5167-3 equations | 0.00e+00 | 5.00e-01 |
| `nozzle_expansibility` | expansibility factor of a nozzle | d_o < d; p2 <= p1; recalled: beta 0.2 to 0.8 (differs by nozzle), p2/p1 >= 0.75 | ISO 5167-3 equations | 1.98e+00 | 1.16e+00 |
| `orifice_coefficient` | discharge coefficient of an orifice plate | d_o <= d; p2 <= p1; recalled: 0.1 <= beta <= 0.75, Re_D >= 5000, p2/p1 >= 0.75 | ISO 5167-2 Reader-Harris/Gallagher | 1.67e+00 | 1.58e+00 |
| `orifice_expansibility` | expansibility factor of an orifice | d_o <= d; p2 <= p1; recalled: 0.1 <= beta <= 0.75, Re_D >= 5000, p2/p1 >= 0.75 | ISO 5167-2 Reader-Harris/Gallagher | 1.05e+00 | 9.44e-01 |
| `orifice_pressure_loss` | permanent pressure loss of an orifice | d_o <= d; p2 <= p1; recalled: 0.1 <= beta <= 0.75, Re_D >= 5000, p2/p1 >= 0.75 | ISO 5167-2 Reader-Harris/Gallagher | 1.57e+00 | 1.47e+00 |
| `orifice_loss_coefficient` | loss coefficient of an orifice | d_o <= d; p2 <= p1; recalled: 0.1 <= beta <= 0.75, Re_D >= 5000, p2/p1 >= 0.75 | ISO 5167-2 Reader-Harris/Gallagher | 3.69e+00 | 1.73e+00 |
| `cv_to_kv` | Kv from Cv | each argument finite, > 0 | exact definitions of Kv and Cv | 0.00e+00 | 3.19e-01 |
| `kv_to_cv` | Cv from Kv | each argument finite, > 0 | exact definitions of Kv and Cv | 0.00e+00 | 2.27e-01 |
| `k_to_kv` | Kv from K | each argument finite, > 0 | exact definitions of Kv and Cv | 9.77e-01 | 1.38e+00 |
| `kv_to_k` | K from Kv | each argument finite, > 0 | exact definitions of Kv and Cv | 2.50e+00 | 1.93e+00 |
| `k_to_cv` | Cv from K | each argument finite, > 0 | exact definitions of Kv and Cv | 1.42e+00 | 1.26e+00 |
| `cv_to_k` | K from Cv | each argument finite, > 0 | exact definitions of Kv and Cv | 2.47e+00 | 2.82e+00 |


## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
