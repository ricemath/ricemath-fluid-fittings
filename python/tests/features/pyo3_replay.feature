Feature: fixture replay through the pyo3 module
  The Rust test fixture_replay_through_pyo3_has_equal_bits in python/pyo3/tests/pyo3_wheel.rs and
  python/tests/test_replay.py (PYRMATHFLUIDFITTINGS_LAYER=pyo3) prove this scenario in the gate wheel step.

  Scenario: fixture replay through pyo3 has equal bits
    Given the installed wheel
    When the fixture replay runs through the pyo3 module
    Then every line passes with equal bits (f64 and f32)
