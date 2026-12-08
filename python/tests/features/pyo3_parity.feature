Feature: pyo3 module parity with the ctypes package
  Proved by the Rust tests in python/pyo3/tests/pyo3_parity.rs (this project has no pytest-bdd).

  Scenario: public names have equal signatures and error classes
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each name exists in both with the same parameter names, kinds and defaults
    And the same inputs give the same bits or the same error class, status, field and reason

  Scenario: f64 and f32 forms match the ctypes package
    Given each function that the ctypes package has in an f64 form and an f32 form
    When the pyo3 module is inspected
    Then it has the same f64 and f32 forms and no other forms

  Scenario: stubs match the compiled module
    Given the stub python/pyrmathfluidfittings/_native_pyo3.pyi and the pyo3 module
    When the stub names and signatures are compared with the runtime module
    Then they are equal
