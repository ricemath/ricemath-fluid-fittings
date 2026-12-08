Feature: pyo3 package python/pyo3
  The Rust tests in python/pyo3/tests/pyo3_package.rs prove these scenarios (this project has no pytest-bdd).

  Scenario: pyo3 package is outside the root workspace
    Given the root Cargo.toml
    When cargo metadata runs from the repository root
    Then python/pyo3 is not a workspace member
    And the only diff in the root Cargo.toml is the exclude = ["python/pyo3"] entry

  Scenario: pyo3 package manifest is pinned and linted
    Given python/pyo3/Cargo.toml
    When it is parsed
    Then crate-type is ["cdylib"]
    And pyo3 has an exact version pin with the features abi3-py311 and extension-module
    And the lint tables equal the root lint tables
    And python/pyo3/Cargo.lock exists

  Scenario: compiled module imports by its full name
    Given the pyo3 module built in develop mode
    When import pyrmathfluidfittings._native_pyo3 runs
    Then the import succeeds and the module name is pyrmathfluidfittings._native_pyo3

  Scenario: no unsafe and no numpy crate
    Given the source of python/pyo3
    When it is searched
    Then it contains no unsafe block and no dependency on the numpy crate
