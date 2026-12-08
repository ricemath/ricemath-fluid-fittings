Feature: package import switch
  Proved by the Rust test in python/pyo3/tests/pyo3_import_switch.rs (this project has no pytest-bdd).

  Scenario: package imports pyo3 when present else ctypes
    Given the pyo3 module is present
    When import pyrmathfluidfittings runs
    Then the package functions come from pyrmathfluidfittings._native_pyo3
    Given the pyo3 module is hidden
    When import pyrmathfluidfittings runs
    Then the package functions come from the ctypes layer
    And both cases export the same names
