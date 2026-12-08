Feature: error classes of the pyo3 module
  The Rust tests in python/pyo3/tests/pyo3_errors.rs prove these scenarios (this project has no pytest-bdd).

  Scenario: error classes match the ctypes layer
    Given python/pyrmathfluidfittings/_errors.py and the pyo3 module
    When the exception classes are compared
    Then each class has the same name, the same base chain, the same fields and the same status number

  Scenario: each Rust error maps to the ctypes class for its status
    Given each C status that the ctypes layer maps to an exception
    When the pyo3 module raises the Rust error for that status
    Then the class is the one the ctypes layer raises for that status
    And an unknown status raises the ctypes fallback class
