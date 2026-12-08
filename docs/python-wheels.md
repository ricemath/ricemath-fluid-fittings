# pyrmathfluidfittings wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each runner below.
It uses maturin with the arguments `build --release --locked --out dist` and Python 3.11.

| Runner | Operating system | CPU | Wheel platform tag | Python tag |
|---|---|---|---|---|
| `ubuntu-24.04` | Linux | x86_64 | `manylinux_*_x86_64` (maturin `manylinux: auto`) | `cp311-abi3` |
| `macos-15` | macOS | arm64 | `macosx_*_arm64` | `cp311-abi3` |
| `windows-2022` | Windows | x86_64 | `win_amd64` | `cp311-abi3` |

The `abi3` tag means that one wheel works on CPython 3.11 and all later versions.
The pyo3 feature `abi3-py311` in `python/pyproject.toml` sets this tag.
No workflow builds a `musllinux` wheel.
The workflow and `pyproject.toml` set no minimum glibc version and no minimum macOS version.

## Contents of a wheel

- The compiled pyo3 module `pyrmathfluidfittings._native_pyo3`. It contains the Rust core.
- The Python package `pyrmathfluidfittings` with the `ctypes` layer (`_native.py`, `_errors.py`, `_functions.py`).
- The marker file `py.typed`.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.

The wheel does not contain the C library. The package uses the pyo3 module when it is present.
The [Python notes](python-notes.md) tell how to see which part is in use.

## Runtime dependencies

None. The list `dependencies` in `python/pyproject.toml` is empty.

## Source distribution

The workflow builds wheels only. It builds no source distribution.
The [install guide](python-install.md) tells how to build a wheel from the repository.

## Releases

The workflow `wheels.yml` keeps the wheels as workflow artifacts.
It uploads no wheel to a package index.
The workflow `release.yml` runs on a tag `v<version>` and makes a release of the Rust crate only.
