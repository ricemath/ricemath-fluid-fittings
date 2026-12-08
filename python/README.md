# pyrmathfluidfittings

Pipe fitting pressure loss coefficients, valve Cv and Kv conversions, and ISO 5167 orifice and nozzle flow
meters. The package calls the C library of the Rust crate `ricemath-fluid-fittings` through `ctypes`; the
wheel holds that library, and every result has the bits of the Rust result.

    pip install pyrmathfluidfittings

    import pyrmathfluidfittings as ff

See `docs/python.md` in the repository for the API.
