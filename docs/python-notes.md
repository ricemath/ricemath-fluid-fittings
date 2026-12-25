# pyrmathfluidfittings: notes for Python users

## Number types

Value arguments are Python numbers: `float` or `int`.
All arguments and results use SI units. Angles are in degrees.
Each function has an `_f32` form that calculates in single precision.
The `_f32` form also returns a Python `float`, but the value is a single-precision number.

```python
import struct

import pyrmathfluidfittings as ff

wide = ff.cv_to_k(10, 0.05)
narrow = ff.cv_to_k_f32(10.0, 0.05)
assert isinstance(wide, float) and isinstance(narrow, float)
assert struct.unpack("<f", struct.pack("<f", narrow))[0] == narrow
```

## Selector arguments

The arguments `meter` (of `mass_flow` and `differential_pressure`) and `taps` (of `orifice_coefficient`) are integer codes.
The package applies `int()` to them before the call.
Meter codes 0 to 2 are orifices with corner, flange or D and D/2 taps.
Codes 3, 4 and 5 are the ISA 1932 nozzle, the long radius nozzle and the venturi nozzle.

## Sequences and arrays

Each function takes scalar arguments and returns one `float`.
The functions do not accept a list, a tuple, an `array`, a `memoryview` or a NumPy array.
Call the function once for each value.

```python
import pyrmathfluidfittings as ff

kv = [ff.cv_to_k(cv, 0.05) for cv in (1.0, 10.0, 100.0)]
assert len(kv) == 3
```

## NaN and infinity

An argument that must be finite raises `InvalidInputError` when it is NaN or infinite.
A result that is not finite raises `NoValueError`.

```python
import pyrmathfluidfittings as ff

try:
    ff.k_to_cv(float("nan"), 0.1)
except ff.InvalidInputError as error:
    print(error.name, error.reason)
```

## Exceptions

A failed calculation raises an exception. All classes derive from `FluidFittingsError`.

| Class | Rust error | C status kind | Also derives from |
|---|---|---|---|
| `InvalidInputError` | `Error::InvalidInput` | 1 | `ValueError` |
| `NoValueError` | `Error::NoValue` | 2 | `ArithmeticError` |
| `NoConvergenceError` | `Error::NoConvergence` | 3 | `ArithmeticError` |
| `NullPointerError` | none | 4 | none |
| `PanicError` | none | 5 | none |
| `UnknownError` | other | other | none |

The field `status` is the C status. For an invalid argument, the status is `kind + 256 * (position + 1)`.
The field `position` is the 0-based position of the argument, and `name` is its name.

```python
import pyrmathfluidfittings as ff

try:
    ff.k_to_cv(-1.0, 0.1)
except ff.InvalidInputError as error:
    assert error.status == 257 and error.kind == 1
    assert error.position == 0 and error.name == "k"
    assert isinstance(error, ValueError)
```

## Keyword arguments and defaults

You can give each argument by position or by keyword. The keyword is the parameter name, for example `d1`.
No argument has a default value.

```python
import pyrmathfluidfittings as ff

assert ff.expansion_sudden(d1=0.05, d2=0.1) == ff.expansion_sudden(0.05, 0.1) == 0.5625
```

## Threads and the GIL

The calculations do not hold the GIL. The pyo3 module releases it with `Python::detach`.
The `ctypes` layer releases it during the native call.
The library has no state, so many threads can call the functions at the same time.
The test `python/tests/test_threads.py` runs all functions on 8 threads and gets the serial results.

## pyo3 module or ctypes layer

The package uses the compiled pyo3 module `_native_pyo3` when it is present.
Otherwise it uses the `ctypes` layer over the C library (see the [install guide](python-install.md)).
Both have the same names, signatures and error classes. The module of a class shows which one is in use.

```python
import pyrmathfluidfittings as ff

# "pyrmathfluidfittings._native_pyo3" or "pyrmathfluidfittings._errors"
print(ff.FluidFittingsError.__module__)
```

## Differences from the Rust API

- Rust returns a `Result`. Python returns a `float` or raises an exception.
- Rust selects the meter and the taps with the enums `Meter` and `Taps`. Python uses integer codes.
- Rust selects the precision with the type `f64` or `f32`. Python uses the `_f32` suffix in the name.
- `__version__` is the version of the Rust core.

## Equal bits

Each result has the same bits as the result of the Rust core.
The test `python/tests/test_replay.py` replays every fixture row in f64 and f32 and compares the bits.

## Source package and free-threaded Python

The source package holds the Rust sources of the library, of the C layer and of the pyo3 module, and it holds no built C library.
The pyo3 module keeps the C exports in its own file, and the ctypes layer loads that file as its last choice; `tools/gen_keep.py` writes the list of exports from the C header.
Free-threaded Python 3.14t uses the cargo feature `free-threaded` in place of the default feature `abi3`, because the abi3 wheels do not work there, and the module then declares that it does not need the GIL.
