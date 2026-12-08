# Milestone FFIT-MS-RELEASE-46cd7462: Release: the next version

- FFIT-OWNER-FIX-CRATES-IO-PACKAGE-AND-RELEASE-WORKFLOW | Owner fix: crates.io package of ricemath-fluid-fittings: include list in Cargo.toml, gate step for the package file list and size, release workflow with trusted publishing | fbaf75648be086d16c0c7ac9df930445237e061a
- FFIT-PYTHON-PYO3-PYRMATHFLUIDFITTINGS | Python pyrmathfluidfittings by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - FFIT-PYTHON-PYO3-PYRMATHFLUIDFITTINGS-1 | pyo3 package python/pyo3 with module pyrmathfluidfittings._native_pyo3 and the error classes of _errors.py | 129840285db72d72eac5d7e2eb67a8c92d25ba15
    - FFIT-PYTHON-WHEEL-PYRMATHFLUIDFITTINGS | Python wheel pyrmathfluidfittings: the Rust C library inside a platform wheel, import package pyrmathfluidfittings, gate step, wheel workflow | 7387c56ec74914dac05c594d039948afe09cb7ef
  - FFIT-PYTHON-PYO3-PYRMATHFLUIDFITTINGS-2 | pyo3 functions with the same names, parameters and defaults as the ctypes package, the import switch and the .pyi stubs | 375046c027a30035870f4e900e8e78375f05185a
  - FFIT-PYTHON-PYO3-PYRMATHFLUIDFITTINGS-3 | pyo3 replay with equal bits, maturin wheel with the pyo3 module and the ctypes layer, gate wheel step, wheels workflow and docs | ba0ae49491995897a38a283fe8b3c5154d398ffe
