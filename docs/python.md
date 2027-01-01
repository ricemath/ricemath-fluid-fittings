# Python package

## Install

```sh
pip install pyrmathfluidfittings
```

```python
import pyrmathfluidfittings
```

- Python: CPython 3.11 or later. The wheel is one abi3 wheel for all these versions.
- Platforms: `.github/workflows/wheels.yml` builds wheels for Linux (manylinux), macOS and Windows.
- The wheel has no runtime dependency.

Build from source: install maturin and a Rust toolchain. Then, in the `python` folder of a checkout, run:

```sh
maturin build --release --locked --out ../target/wheels
```

Install the wheel from `target/wheels` with `pip install`.

## Package

The folder `python/pyrmathfluidfittings` is the source of the PyPI package `pyrmathfluidfittings`. maturin builds
it (`python/pyproject.toml`: `bindings = "pyo3"`, `module-name = "pyrmathfluidfittings._native_pyo3"`, abi3 for
CPython 3.11 and later). The wheel holds the pyo3 module of `python/pyo3` and the ctypes layer
(`_native.py`, `_functions.py`, `_errors.py`). When installed, the wheel uses the compiled module
`pyrmathfluidfittings._native_pyo3`; the import falls back to the ctypes layer only when that module is absent.
The wheel needs Python 3.11 or later; the ctypes layer from a checkout runs on 3.10.

The gate (`tools/gate.sh`) builds it, installs it in a fresh virtual environment, checks that
`pyrmathfluidfittings._native_pyo3` is the compiled module in use and replays every fixture line through it
with equal bits (f64 and f32).

Without the compiled module, the ctypes loader tries, in this order: the path in `RICEMATH_FLUID_FITTINGS_LIB`,
the library in `_lib/` of the package, and `target/release/` of a repository checkout.

## Call overhead: ctypes vs pyo3

Both layers return the same bits; they differ only in the cost of one call. Measured with `timeit` on
`expansion_sudden(0.5, 1.0)`, x86_64 Linux, CPython 3.14, release builds:

- pyo3 module: about 0.27 µs per call (268 ns, best of 5 × 1 000 000 calls).
- ctypes layer: about 7.2 µs per call (7161 ns), about 27 times the pyo3 cost.

The ctypes layer converts each argument and checks the status in Python; the pyo3 module does it in Rust.

## Why ctypes

The ctypes layer calls the C library of `capi/`. It needs no compiler, and every result has the bits of the
Rust core (see [docs/c-api.md](c-api.md)). It is the fallback when the compiled module is absent.

## Setup

1. Build the C library: `cargo build --release -p ricemath-fluid-fittings-capi`.
2. Put the package on the path: `PYTHONPATH=python`.
3. Optional: set `RICEMATH_FLUID_FITTINGS_LIB` to the path of the shared library
   (for example `target/release/libricemath_fluid_fittings_capi.so`). Without it the loader looks in the build folder.

If the library is not found, the import raises `LibraryNotFoundError`.

## API

Each function takes floats and returns a float. Selector arguments (`meter`, `taps`) are the integer codes of the C header.
Each function has an `_f32` form that calls the single-precision C function and returns the result as a float.
A nonzero C status raises an exception; nothing is returned in that case.

Scalar functions with real parameters also have these forms. Replace `name` with a base name
in the table below; `entrance_sharp` and `exit_normal` have no real parameters and no such forms.
The available forms are recorded in [number-forms.tsv](number-forms.tsv).
See [Number types](../python/README.md#number-types) for examples and input limits.

| Python name pattern | Arguments | Result |
|---|---|---|
| `name_ratio` | `int`, `fractions.Fraction` or `float`; all `numpy.float32` inputs use single precision | `float` |
| `name_i64` | `int` values that fit the checked integer range | `float` |

The C column names the f64 entry point; append `_f32` for the f32 entry point.

| Python name | f32 name | C function (f64 and f32) |
|---|---|---|
| `change_k_basis` | `change_k_basis_f32` | `rm_fluidfittings_change_k_basis` |
| `pressure_drop` | `pressure_drop_f32` | `rm_fluidfittings_pressure_drop` |
| `k_from_pressure_drop` | `k_from_pressure_drop_f32` | `rm_fluidfittings_k_from_pressure_drop` |
| `bend_rounded` | `bend_rounded_f32` | `rm_fluidfittings_bend_rounded` |
| `bend_miter` | `bend_miter_f32` | `rm_fluidfittings_bend_miter` |
| `contraction_sudden` | `contraction_sudden_f32` | `rm_fluidfittings_contraction_sudden` |
| `contraction_rounded` | `contraction_rounded_f32` | `rm_fluidfittings_contraction_rounded` |
| `contraction_conical` | `contraction_conical_f32` | `rm_fluidfittings_contraction_conical` |
| `contraction_beveled` | `contraction_beveled_f32` | `rm_fluidfittings_contraction_beveled` |
| `diffuser_conical` | `diffuser_conical_f32` | `rm_fluidfittings_diffuser_conical` |
| `diffuser_curved` | `diffuser_curved_f32` | `rm_fluidfittings_diffuser_curved` |
| `diffuser_pipe_reducer` | `diffuser_pipe_reducer_f32` | `rm_fluidfittings_diffuser_pipe_reducer` |
| `entrance_sharp` | `entrance_sharp_f32` | `rm_fluidfittings_entrance_sharp` |
| `entrance_rounded` | `entrance_rounded_f32` | `rm_fluidfittings_entrance_rounded` |
| `entrance_angled` | `entrance_angled_f32` | `rm_fluidfittings_entrance_angled` |
| `entrance_beveled` | `entrance_beveled_f32` | `rm_fluidfittings_entrance_beveled` |
| `entrance_beveled_orifice` | `entrance_beveled_orifice_f32` | `rm_fluidfittings_entrance_beveled_orifice` |
| `entrance_distance` | `entrance_distance_f32` | `rm_fluidfittings_entrance_distance` |
| `exit_normal` | `exit_normal_f32` | `rm_fluidfittings_exit_normal` |
| `expansion_sudden` | `expansion_sudden_f32` | `rm_fluidfittings_expansion_sudden` |
| `isa_1932_nozzle_coefficient` | `isa_1932_nozzle_coefficient_f32` | `rm_fluidfittings_isa_1932_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `isa_1932_nozzle_coefficient`. |
| `long_radius_nozzle_coefficient` | `long_radius_nozzle_coefficient_f32` | `rm_fluidfittings_long_radius_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `long_radius_nozzle_coefficient`. |
| `venturi_nozzle_coefficient` | `venturi_nozzle_coefficient_f32` | `rm_fluidfittings_venturi_nozzle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `venturi_nozzle_coefficient`. |
| `nozzle_expansibility` | `nozzle_expansibility_f32` | `rm_fluidfittings_nozzle_expansibility` |
| `orifice_coefficient` | `orifice_coefficient_f32` | `rm_fluidfittings_orifice_coefficient` |
| `orifice_expansibility` | `orifice_expansibility_f32` | `rm_fluidfittings_orifice_expansibility` |
| `orifice_pressure_loss` | `orifice_pressure_loss_f32` | `rm_fluidfittings_orifice_pressure_loss` |
| `orifice_loss_coefficient` | `orifice_loss_coefficient_f32` | `rm_fluidfittings_orifice_loss_coefficient` |
| `orifice_quarter_circle_coefficient` | `orifice_quarter_circle_coefficient_f32` | `rm_fluidfittings_orifice_quarter_circle_coefficient` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `orifice_quarter_circle_coefficient`. |
| `orifice_coefficient_from_loss` | `orifice_coefficient_from_loss_f32` | `rm_fluidfittings_orifice_coefficient_from_loss` |
| `mass_flow` | `mass_flow_f32` | `rm_fluidfittings_mass_flow` |
| `differential_pressure` | `differential_pressure_f32` | `rm_fluidfittings_differential_pressure` |
| `cv_to_kv` | `cv_to_kv_f32` | `rm_fluidfittings_cv_to_kv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `cv_to_kv`. |
| `kv_to_cv` | `kv_to_cv_f32` | `rm_fluidfittings_kv_to_cv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `kv_to_cv`. |
| `k_to_kv` | `k_to_kv_f32` | `rm_fluidfittings_k_to_kv` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `k_to_kv`. |
| `kv_to_k` | `kv_to_k_f32` | `rm_fluidfittings_kv_to_k` Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `kv_to_k`. |
| `k_to_cv` | `k_to_cv_f32` | `rm_fluidfittings_k_to_cv` |
| `cv_to_k` | `cv_to_k_f32` | `rm_fluidfittings_cv_to_k` |

Result types: every calculation returns a `float`.

| Python name | Type | C function |
|---|---|---|
| `__version__` | `str`, the core crate version | `rm_fluidfittings_version` |

Error classes (all but `LibraryNotFoundError` derive from `FluidFittingsError`):

| Class | C kind | Also derives from |
|---|---|---|
| `FluidFittingsError` | any | `Exception` |
| `InvalidInputError` | 1 | `ValueError` |
| `NoValueError` | 2 | `ArithmeticError` |
| `NoConvergenceError` | 3 | `ArithmeticError` |
| `NullPointerError` | 4 | none |
| `PanicError` | 5 | none |
| `UnknownError` | other | none |
| `LibraryNotFoundError` | none (import time) | `OSError` |

Warning class: `NearLimitWarning` derives from `UserWarning`. It is issued through `warnings.warn`; the
last section of this page says when.

Fields of an error: `status` (the C code), `kind`, `kind_name`, `name` (the argument), `reason`, `position`
(0-based position of the argument, or `None`), and, when the C detail sets them, `expected`, `found`, `index`,
`expected_value` and `found_value`.

## Threads

The C library has no state, so calls may run at the same time. Each Python call makes its own detail struct,
and `ctypes` releases the interpreter lock during the native call. The test `python/tests/test_threads.py`
runs every fixture call 4 times on 8 threads and compares packed result bits, error classes, statuses
and argument names with the serial run. It also checks that the replay completes within 20 seconds.

## Equal bits

A result has the bits of the Rust core. The test `python/tests/test_replay.py` replays every fixture row of the
Rust core (f64 and f32) and compares the result bits, the status and the field name.

## Example

Run the example from the repository root after building the C library:

```sh
PYTHONPATH=python python3 python/examples/example.py
```

The example is `python/examples/example.py`. It prints the same lines as the C example in [docs/c-api.md](c-api.md).
The test `python/tests/test_example.py` runs it in a separate Python process and compares its output with the block below, and that block with the C block.

<!-- expected output of python/examples/example.py -->
```text
cv_to_k(10, 0.05) = 133.56264158929
expansion_sudden(0.05, 0.1) = 0.5625
orifice_coefficient = 0.606201014815612
mass_flow = 0.563809855062128 kg/s
differential_pressure = 100 Pa
cv_to_k_f32(10, 0.05) = 133.563
k_to_cv(-1, 0.1): code=257 kind=1 name=invalid_input argument=0
field=k reason=must be finite and greater than 0
```

## Uncertain inputs

A function also takes an uncertain number in place of a plain number: any object with a numeric `nominal` and a
finite `std_dev` of 0 or more, with the `+`, `-` and `*` operators of your uncertainty package. The plain call
does not change: it takes plain numbers, returns a `float` with the same bits as before and does not import
`pyrmathuncertain`. Every function that `docs/uncertainty-scope.md` marks in scope has this form.

### Plain and uncertain calls side by side

```python
import pyrmathfluidfittings as ff

plain = ff.pressure_drop(0.5, 1000.0, 2.0)
k = measured(nominal=0.5, std_dev=0.05)  # an uncertain number from your uncertainty package
result = ff.pressure_drop(k, 1000.0, 2.0)
print(plain, result.nominal == plain, result.std_dev)
```

```text
1000.0 True 100.0
```

The plain call does not change. The two calls use the same function name and the same argument order. The
uncertain call changes only the measured inputs, and its nominal result has the bits of the plain result.

- Shared input: when one uncertain input is used in two calls, the difference of the results has the standard
  deviation of the combined derivative, not that of two independent values.
- C errors: the call raises the error class of the binding, and `error.name` is the input or output. A negative,
  infinite or NaN `std_dev` raises `InvalidInputError`. An output that cannot be found raises `NoValueError`.
- Limits and corners: near a corner or an input limit the call returns the result and issues
  `NearLimitWarning`, which derives from `UserWarning`, through `warnings.warn`.
