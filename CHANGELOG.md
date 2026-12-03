# Changelog

## Unreleased

- Python package `python/ricemath_fluid_fittings` (ctypes over the C library, f64 and f32, fixture replay, thread test and a checked example in `docs/python.md`; not published).
- WebAssembly module `wasm/` with a private JavaScript wrapper, f64 and f32 calls, fixture replay and a gate-checked Node example in `docs/wasm.md` (not published).
- C library `capi/` (static, shared and no_std static library, generated header `capi/include/ricemath_fluidfittings.h`, every function in f64 and f32, not published).

## 0.1.0 (not yet published)

- Functions of release 0.1 (32): `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`,
  `change_k_basis`, `pressure_drop`, `k_from_pressure_drop`, `expansion_sudden`, `contraction_sudden`,
  `contraction_rounded`, `contraction_conical`, `diffuser_conical`, `entrance_sharp`, `entrance_rounded`,
  `entrance_angled`, `entrance_beveled`, `entrance_distance`, `exit_normal`, `bend_rounded`, `bend_miter`,
  `orifice_coefficient`, `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient`,
  `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`,
  `nozzle_expansibility`, `mass_flow`, `differential_pressure`.
- Validation report: `examples/validation_report.rs` and its output `docs/validation-report.json`, the
  largest route O error of each function for f64 and f32.

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks and the stable
  ratio `Ratio`, and the meter enums `Taps` and `Meter`.
- The valve conversions (`cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`), the basis
  functions (`change_k_basis`, `pressure_drop`, `k_from_pressure_drop`) and `expansion_sudden`, with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 22 functions; fixtures for all of them with an mpmath oracle and
  fluids values; fixture and spec checks in the gate.
