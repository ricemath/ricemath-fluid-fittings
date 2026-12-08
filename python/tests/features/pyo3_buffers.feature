Feature: pyo3 module inputs and the GIL
  Proved by the Rust tests in python/pyo3/tests/pyo3_buffers.rs (this project has no pytest-bdd).

  Scenario: slice inputs through the buffer protocol
    Given the ctypes package, whose every parameter is a scalar float
    When a bytes-like buffer, an array.array or a memoryview is passed to a function of either layer
    Then the ctypes package has no slice function
    And both layers reject the buffer

  Scenario: GIL is released around pure math
    Given a pure math function of the pyo3 module
    When two Python threads call it at the same time
    Then both calls return the ctypes result
    And the source wraps each call in Python::detach (the allow_threads of pyo3 before 0.26)
