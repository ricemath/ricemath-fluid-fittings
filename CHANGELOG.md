# Release notes

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: six functions that crates.io 0.1.1 did not have: `contraction_beveled`, `diffuser_curved`, `diffuser_pipe_reducer`, `entrance_beveled_orifice`, `orifice_quarter_circle_coefficient` and `orifice_coefficient_from_loss`.
- Rust: new batch functions `change_k_basis_batch`, `expansion_sudden_batch`, `k_from_pressure_drop_batch` and `pressure_drop_batch`. Each one takes slices of inputs and fills a slice of results. Each result has the same bits as the function for one value, or its error.
- Rust: if a slice has the wrong length, a batch function gives `BatchError::LengthMismatch` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- ARM64 NEON batch kernels for `f64` and `f32` with scalar result bits and errors.
  The gate requires ARM64 cross tools and tests the kernels under QEMU.

- Optional `simd` feature: AVX2 batch kernels with runtime dispatch and scalar fallback.
  Each lane keeps the scalar result bits and errors.

- Go package files in `go/` (build from a checkout; `go get` does not work yet).
- No change to the other functions or their results. The Python package has no batch functions.

## 0.1.1 (2026-12-08)

- Rust: crate `ricemath-fluid-fittings` 0.1.1 on crates.io (2026-12-08).
- Python: package `pyrmathfluidfittings` 0.1.1 on PyPI (2026-12-09). It calls the C library and works with f64 and f32.
- JavaScript and TypeScript: package `@ricemath/fluid-fittings` 0.1.1 on npm (2026-12-12). It runs the library as WebAssembly and works with f64 and f32.
- The C library (`capi/`) has a static library, a shared library and a header for every function, in f64 and f32. You build it from a checkout.

## 0.1.0 (2026-12-08)

First release of the Rust crate on crates.io. It has 32 functions, each for f32 and f64.

- Valve ratings: `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`.
- Pressure drop and pipe size: `change_k_basis`, `pressure_drop`, `k_from_pressure_drop`.
- Changes of pipe size: `expansion_sudden`, `contraction_sudden`, `contraction_rounded`, `contraction_conical`, `diffuser_conical`.
- Entrances and exits: `entrance_sharp`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_distance`, `exit_normal`.
- Bends: `bend_rounded`, `bend_miter`.
- Orifice plates: `orifice_coefficient`, `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient`.
- Nozzles: `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`, `nozzle_expansibility`.
- Flow through a meter: `mass_flow`, `differential_pressure`.
- Every function checks its inputs and returns an error for a value that is out of range.
- A validation report, `docs/validation-report.json`, gives the largest error of each function for f64 and f32.
