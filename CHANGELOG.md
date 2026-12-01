# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks and the stable
  ratio `Ratio`, and the meter enums `Taps` and `Meter`.
- The valve conversions (`cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`), the basis
  functions (`change_k_basis`, `pressure_drop`, `k_from_pressure_drop`) and `expansion_sudden`, with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 22 functions; fixtures for all of them with an mpmath oracle and
  fluids values; fixture and spec checks in the gate.
