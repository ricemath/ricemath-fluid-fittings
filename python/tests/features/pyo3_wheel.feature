Feature: maturin wheel of pyrmathfluidfittings with the pyo3 module
  The Rust tests in python/pyo3/tests/pyo3_wheel.rs prove these scenarios (this project has no pytest-bdd).
  The ignored tests run in the wheel step of tools/gate.sh, which builds the wheel first.

  Scenario: installed wheel uses the compiled module
    Given the wheel built from the head and installed in a fresh virtual environment
    When import pyrmathfluidfittings runs
    Then pyrmathfluidfittings._native_pyo3 is the compiled module in use

  Scenario: wheel holds pyo3 module and ctypes layer
    Given the built wheel
    When its file list is read
    Then it holds the abi3 pyo3 module and the ctypes layer

  Scenario: pyproject builds with maturin pyo3 abi3
    Given python/pyproject.toml
    When it is parsed
    Then the build backend is maturin with bindings = "pyo3", module-name = "pyrmathfluidfittings._native_pyo3" and abi3

  Scenario: wheels workflow builds with maturin-action without publish
    Given .github/workflows/wheels.yml
    When it is parsed
    Then it uses maturin-action for Linux, macOS and Windows
    And it has no publish step and no secret reference

  Scenario: docs describe the compiled module
    Given docs/python.md
    When it is read
    Then it states that the wheel uses the compiled module and has a ctypes vs pyo3 call-overhead note
