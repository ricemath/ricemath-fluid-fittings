# pyrmathfluidfittings

This package calculates pressure losses in pipe fittings for Python users.
It gives loss coefficients (K) for bends, contractions, diffusers, entrances, exits and expansions.
It converts between K, the valve coefficient Cv and the flow factor Kv.
It also calculates orifice and nozzle flow meters to ISO 5167.
Each result has the same bits as the result of the Rust core.

## Install

```sh
pip install pyrmathfluidfittings
```

- Python: CPython 3.11 or later (one abi3 wheel for all these versions).
- Wheels: Linux (manylinux), macOS and Windows.
- A wheel has no runtime dependency.

More information is in the [install guide](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathfluidfittings as ff

print(f"{ff.cv_to_kv(10.0):.15g}")
print(f"{ff.expansion_sudden(0.05, 0.1):.15g}")
flow = ff.mass_flow(5, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0)
print(f"{flow:.15g} kg/s")
```

Output:

```text
8.64977655442302
0.5625
0.885279479305701 kg/s
```

The first argument of `mass_flow` is the meter code. Code 5 is the venturi nozzle.

## What you can calculate

Each function returns a `float`.
Each function also has an `_f32` form that calculates in single precision.

- K basis and pressure drop: `change_k_basis`, `pressure_drop`, `k_from_pressure_drop`.
- Bends: `bend_rounded`, `bend_miter`.
- Contractions: `contraction_sudden`, `contraction_rounded`, `contraction_conical`, `contraction_beveled`.
- Diffusers: `diffuser_conical`, `diffuser_curved`, `diffuser_pipe_reducer`.
- Entrances: `entrance_sharp`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`,
  `entrance_beveled_orifice`, `entrance_distance`.
- Exits and expansions: `exit_normal`, `expansion_sudden`.
- Nozzles (ISO 5167): `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`,
  `venturi_nozzle_coefficient`, `nozzle_expansibility`.
- Orifices (ISO 5167): `orifice_coefficient`, `orifice_expansibility`, `orifice_pressure_loss`,
  `orifice_loss_coefficient`, `orifice_quarter_circle_coefficient`, `orifice_coefficient_from_loss`.
- Flow meters: `mass_flow`, `differential_pressure`.
- Valve coefficients: `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`.
- Version: `__version__` is a `str` with the version of the Rust core.

The full API is in the [Python guide](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python.md).

## Errors and number types

Value arguments are Python numbers (`float` or `int`).
Selector arguments (`meter`, `taps`) are integer codes.
The [C API guide](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) gives the codes.

A failed calculation raises an exception and returns no value.
All these classes derive from `FluidFittingsError`:

| Class | Also derives from |
|---|---|
| `InvalidInputError` | `ValueError` |
| `NoValueError` | `ArithmeticError` |
| `NoConvergenceError` | `ArithmeticError` |
| `NullPointerError` | none |
| `PanicError` | none |
| `UnknownError` | none |

`LibraryNotFoundError` derives from `OSError`. The import raises it when it cannot load the native library.

An error has these fields: `status`, `kind`, `kind_name`, `name` (the argument), `reason` and `position`.
Some errors also set `expected`, `found`, `index`, `expected_value` and `found_value`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json)
covers 32 functions with 2,905 f64 rows and 2,857 f32 rows. These include 445 error rows for each type.
Route O uses mpmath at 60 digits. Route S does an independent check at 100 digits.
Route X compares 2,068 f64 and 2,034 f32 rows with fluids 1.3.1 float64 values. Route X is partial.
Route P checks properties, for example round trips, limits, scaling and monotonicity.
The Python package replays every row of the Rust core and gets equal bits.

## Rust core

The package calls the Rust crate
[ricemath-fluid-fittings](https://crates.io/crates/ricemath-fluid-fittings).
The wheel holds a compiled pyo3 module of that crate.

## Licence

`MIT OR Apache-2.0`
