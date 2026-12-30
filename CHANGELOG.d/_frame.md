# Release notes

## Unreleased

<!-- parts -->
- Docs: the reference parts of the withdrawn functions in `docs/ada.md` (the four Kv functions, `Orifice_Quarter_Circle_Coefficient` and the three nozzle coefficients) no longer show an example; each says it is withdrawn. The uncertainty example in `docs/ada.md` now uses `Orifice_Coefficient_From_Loss` instead of the withdrawn orifice function. The C# quick example in `csharp/README.md` now uses `CvToKPropagate` instead of `KToKvPropagate`. `Mass_Flow` and `Differential_Pressure` in `docs/ada.md`, and `mass_flow` and `differential_pressure` in `docs/perl.md` and the ISO 5167 guide, stay as they are: their examples use the orifice meters, which are not withdrawn. The gate step `tools/check_withdrawn_examples.py` checks the page code blocks, with a self-test.
- `simd` on x86-64: the AVX2 batch kernels were slower than the plain batch in 22 of 24 measured rows, so they are removed. `batch_kernel()` gives `scalar` on x86-64. Results are unchanged. NEON is unchanged (not measured).

- Pages for Kotlin, PHP, Swift and Visual Basic say that the packages are in preparation; the Languages line links to them.
- Rust API change (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `uncertain` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value goes from one ricemath library to another with no conversion. `Fraction` is also exported, and `Measured::from_fraction` gives an input with no uncertainty. `Measured::new` now gives the shared `UncertainError`; `?` changes it into the error of this library with the same text. The C structs, the headers and every result are the same.

Changes after the last release:

- Repository: `tools/check_basics.py` checks files, versions, workflows, links and words (gate step, with a self-test). Release workflows make a parts list (SBOM) and a build proof; the C archives carry a pkg-config file (`tools/c_pkg_config.py`); `wheels.yml` publishes on a `py-v*` tag. `python/tests/gil_probe.py` checks the lock state around the import. The Fortran and R package files now say 0.1.2.

- C library: the shared library no longer names the folder of the build machine. A program that is linked with it now finds it where it is installed, on Linux and macOS.

- Wheels: every step of `.github/workflows/wheels.yml` that runs `maturin build` first runs `tools/python/stage_licences.sh` (it copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/`, and stops when one is missing). Each wheel job runs `tools/python/check_wheel_licences.py` on its wheels before the upload. `tests/wheel_licence_files.rs` checks both calls.

- Licences: `NOTICE` holds the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py`; `tools/gate.sh` checks it with `--check`). The wheel and the npm package and the C archive carry `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE`. `NOTICE` names libm as MIT only.
- Rust: the library builds with the minimum Rust version of `Cargo.toml` (1.85). The wasm dispatch table no longer needs a `_` const argument. `tools/gate.sh` has an MSRV step (`cargo check --lib` with that toolchain; it says when the toolchain is not installed, and fails in CI). No result changes.
- Ada: `tools/gate.sh` now runs gnatcheck (it finds the tool in `$HOME/.local/opt/gnatcheck/gate-bin`, reads the rules by full path, stops on any finding and prints it); the rules file has the four valid rules, and `Diffuser_Conical` in the Ada uncertain package is split into helpers (cyclomatic complexity 23 to under 20) with no change of result.
- Package: the crate package leaves out the tests of the repository (documents, lint, generators, language ports); `tools/gate.sh` and `release-ci.yml` (native, Alpine and emulated jobs) now run the tests of the unpacked package, and the gate still runs every left-out test.
- Withdrawn functions: the nozzle coefficients, `orifice_quarter_circle_coefficient`, `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, their `_propagate` and `_u` forms, and `mass_flow` and `differential_pressure` for the nozzle meters now return `Error::NoValue` for every input. No clear free source was found; this is caution. The owner decided on 2026-12-25. `cv_to_k` and `k_to_cv` no longer call the Kv functions: they use 1 psi and 1000 kg/m3 (NASA KSC-STD-Z-0017 Eq. 1 prints 890.3, 0.09 % higher), and the last bit of some results changes. See [docs/WITHDRAWN.md](docs/WITHDRAWN.md).
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests, not on every task branch push; concurrent runs of a ref are cancelled except for tags and release branches.
- C library: `_u` and `_f32_u` measured exports for the nine nozzle and orifice functions that gained uncertain forms (`isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`, `nozzle_expansibility`, `orifice_expansibility`, `orifice_pressure_loss`, `orifice_loss_coefficient`, `orifice_quarter_circle_coefficient`, `orifice_coefficient_from_loss`); their f64 `_propagate` exports already existed. The Python keep list is regenerated from the header.
- Ada: Measured overloads for `Kv_To_K`, `K_To_Cv`, `Cv_To_K` and the five `Entrance_*` functions (the first half of the missing set; the diffuser, contraction and other entrance forms follow). Rounded and distance entrances keep the seam rule.
- Gate: `tools/check_uncertain_forms.py` fails when a function that `docs/uncertainty-scope.md` lists as in scope has no `_u` or `_propagate` form in the C header.
- Ada: Measured overloads for `Contraction_Sudden`, `Contraction_Rounded`, `Contraction_Conical`, `Contraction_Beveled`, `Diffuser_Conical`, `Diffuser_Curved` and `Diffuser_Pipe_Reducer` (the rest of the missing set; every function with a `_u` form in the C header now has an Ada overload). The beveled contraction and the conical diffuser keep the seam rules.
- Ada: Measured overloads for the twelve meter functions `Orifice_Coefficient`, `Orifice_Expansibility`, `Orifice_Pressure_Loss`, `Orifice_Loss_Coefficient`, `Orifice_Quarter_Circle_Coefficient`, `Orifice_Coefficient_From_Loss`, `Isa_1932_Nozzle_Coefficient`, `Long_Radius_Nozzle_Coefficient`, `Venturi_Nozzle_Coefficient`, `Nozzle_Expansibility`, `Mass_Flow` and `Differential_Pressure`. They agree with `tests/data/uncertain_reference.tsv`; the orifice coefficient corner at d = 0.07112 m gives a `near_limit: d` note. `docs/ada.md` shows a plain call and a call with an uncertainty.
- Ada coverage test (`tests/ada_coverage.rs`, run by the gate): every function of the C header with a `_u` or `_propagate` form must have a same-name subprogram in the Ada uncertainty spec, or a reasoned entry in the test's exception list. A test on a temporary copy of `ada/` proves that a removed form fails the test and is named. The exception list is empty: all functions have an Ada form.
- Python: the release workflow builds a source package (no built C library inside) and wheels for free-threaded Python 3.14t; both are uploaded as `extra-` artifacts and not published.
- COBOL: the gate builds and runs the replay test and the measured example with `cobc -x -Wall`; a missing `cobc` is an error.
- C archives: Windows on ARM64, and `x86-64-v3` and `x86-64-v4` builds for Linux and Windows x86-64; the normal archives stay baseline.
- Excel: a `_U` function beside each of the 36 in-scope functions (add-in and XLL). The arguments are the inputs, then one
  standard deviation for each input; the result is a row of value, std_dev and note. Plain calls do not change.
  Both are compared with `tests/data/uncertain_reference.tsv`.
- C#: `Measured` inputs and `UncertainResult` for every in-scope method, same-name overloads, `*Propagate` methods with a
  correlation matrix, new error kinds `InvalidStdDev` and `Unavailable`, and a README section with plain and measured
  calls side by side. Plain calls do not change. The gate runs the documented example.
- Java: `Measured` inputs and `MeasuredResult` for every in-scope method, same-name overloads, and a README
  section with plain and measured calls side by side. Plain calls do not change. The gate runs the documented example.

- Ada: `Uncertain` package with `Measured` inputs, same-name overloads for the basis, bend, expansion and
  valve functions (partial: other in-scope functions are not yet done), result gradients and `Note` with `Image`.
- COBOL: generated copybooks `RMFFUDAT` and `RMFFUNC` with a `-U` paragraph for every in-scope function
  (arrays passed by reference to the C `_propagate` exports), gradient and note fields, `NOTE-TEXT-U`,
  the example `cobol/examples/uncertain.cob` and `cobol/README.md`. Plain calls do not change.
- Fortran: `measured` and `measured_out` types and same-name measured calls for every in-scope function
  (calls of the C `_propagate` exports), with an optional correlation matrix, gradients, `note_text`,
  `note_kind` and `note_position`. The plain procedures are kept as specifics and do not change.
- MATLAB and Octave: every in-scope function takes scalar structs `struct('value', v, 'std_dev', u)` mixed
  with plain numbers (through the MEX gateway and the C `_propagate` exports) and returns a struct with
  value, std_dev, gradient and near_limit. A struct array is an error. Plain calls do not change.
- JavaScript: every in-scope function takes `{ value, stdDev }` records mixed with plain numbers and
  returns value, stdDev and gradient (new WebAssembly export `rm_fluidfittings_wasm_propagate`).
  Plain calls do not change.

- Optional C `_propagate` exports for every in-scope function: correlated propagation with a row-major
  correlation matrix, an optional gradient, near_limit and unavailable notes.

- NuGet package `RiceMath.FluidFittings` with the C library for linux-x64, linux-arm64,
  osx-x64, osx-arm64 and win-x64, and the workflow `nuget.yml` that publishes it on a `v*` tag.

- Compatibility pins for plain Rust and C signatures and scalar result bits,
  a scalar benchmark baseline, and an uncertainty scope and seam inventory.

- ARM64 NEON batch kernels for `f64` and `f32` with scalar result bits and errors.
  The gate requires ARM64 cross tools and tests the kernels under QEMU.

- Optional `simd` feature: AVX2 batch kernels with runtime dispatch and scalar fallback.
  Each lane keeps the scalar result bits and errors.

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: six functions that crates.io 0.1.1 did not have: `contraction_beveled`, `diffuser_curved`, `diffuser_pipe_reducer`, `entrance_beveled_orifice`, `orifice_quarter_circle_coefficient` and `orifice_coefficient_from_loss`.
- Rust: new batch functions `change_k_basis_batch`, `expansion_sudden_batch`, `k_from_pressure_drop_batch` and `pressure_drop_batch`. Each one takes slices of inputs and fills a slice of results. Each result has the same bits as the function for one value, or its error.
- Rust: if a slice has the wrong length, a batch function gives `BatchError::LengthMismatch` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- Go package files in `go/` (build from a checkout; `go get` does not work yet).
- No change to the other functions or their results. The Python package has no batch functions.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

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
