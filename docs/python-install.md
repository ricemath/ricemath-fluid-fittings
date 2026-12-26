# Install pyrmathfluidfittings

## Requirements

- CPython 3.11 or later (`requires-python = ">=3.11"`).
- One wheel serves all these versions. Its tag is `cp311-abi3`.
- The package has no runtime dependency.

The [wheels page](python-wheels.md) lists the platforms that have a wheel.

## Install with pip

```sh
pip install pyrmathfluidfittings
```

## Install in a virtual environment

A virtual environment keeps the package apart from the system Python.

Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathfluidfittings
```

Windows (PowerShell):

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathfluidfittings
```

## Check the installation

Run this code. It imports the package and calls one function.

```python
import pyrmathfluidfittings as ff

print(ff.__version__)
print(f"{ff.cv_to_k(10.0, 0.05):.15g}")
```

The second line of the output is `133.56264158929`.

## Build from source

Use this procedure when no wheel matches your platform.

1. Install Rust. The file `rust-toolchain.toml` selects the `stable` channel.
2. Install maturin 1.8 or later, but earlier than 2 (from `[build-system]` of `python/pyproject.toml`).
3. Get the source of the repository.
4. In the folder `python`, build the wheel with the command that the project checks use:

   ```sh
   maturin build --release --locked --out dist
   ```

5. Install the wheel from `python/dist`:

   ```sh
   pip install dist/pyrmathfluidfittings-0.1.2-cp311-abi3-*.whl
   ```

The wheel contains the compiled pyo3 module. It needs no other library.

## Use a self-built C library

The package also has a `ctypes` layer over the C library of the repository.
The package uses this layer only when the compiled pyo3 module is not present, for example in a source checkout.

1. Build the C library from the repository root:

   ```sh
   cargo build --release -p ricemath-fluid-fittings-capi
   ```

2. Set the environment variable `RICEMATH_FLUID_FITTINGS_LIB` to the full path of the library file.
   The file is `libricemath_fluid_fittings_capi.so` on Linux,
   `libricemath_fluid_fittings_capi.dylib` on macOS and `ricemath_fluid_fittings_capi.dll` on Windows.
3. Put the folder `python` on `PYTHONPATH`.

Without the variable, the layer tries `pyrmathfluidfittings/_lib/<library file>`, then `target/release/<library file>`.

When the layer cannot load a library, the import raises `LibraryNotFoundError`.
This class derives from `OSError`. The message starts with `Cannot load RICEMATH_FLUID_FITTINGS_LIB=`.
The message also gives the two default paths and the error of the operating system.

## Uninstall

```sh
pip uninstall pyrmathfluidfittings
```
