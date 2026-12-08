//! Scenarios of `python/tests/features/pyo3_errors.feature`.

mod common;

/// Scenario: error classes match the ctypes layer.
const CLASSES: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import pyrmathfluidfittings._errors as ce
import pyrmathfluidfittings._native_pyo3 as po
names = [n for n, v in vars(ce).items() if isinstance(v, type) and issubclass(v, ce.FluidFittingsError)]
assert len(names) == 7, names
for n in names:
    a, b = getattr(ce, n), getattr(po, n)
    assert a.__name__ == b.__name__ == n, n
    assert [c.__name__ for c in a.__mro__] == [c.__name__ for c in b.__mro__], n
    assert [c for c in a.__mro__ if c.__module__ == "builtins"] == [c for c in b.__mro__ if c.__module__ == "builtins"], n
    assert a.__doc__ == b.__doc__, n
pyo3_names = sorted(n for n, v in vars(po).items() if isinstance(v, type) and issubclass(v, po.FluidFittingsError))
assert pyo3_names == sorted(names), pyo3_names
print("OK")
"#;

/// Scenario: each Rust error maps to the ctypes class for its status.
const MAPPING: &str = r#"
import sys
sys.path.insert(0, sys.argv[1])
import pyrmathfluidfittings._errors as ce
from pyrmathfluidfittings._native import Detail
import pyrmathfluidfittings._native_pyo3 as po

def by_ctypes(status, name, reason):
    d = Detail()
    d.field, d.reason = name.encode(), reason.encode()
    try:
        ce.check(status, d)
    except ce.FluidFittingsError as e:
        return e
    raise AssertionError(status)

def same(a, b, what):
    assert type(a).__name__ == type(b).__name__, (what, type(a), type(b))
    assert isinstance(b, po.FluidFittingsError), what
    assert vars(a) == vars(b), (what, vars(a), vars(b))
    assert str(a) == str(b), (what, str(a), str(b))

# Each C status of a kind (1 to 6), statuses with an argument position, and unknown kinds.
for status in [1, 2, 3, 4, 5, 6, 257, 769, 7, 255, 263]:
    try:
        po.raise_status(status, "d1", "must be > 0")
    except po.FluidFittingsError as b:
        same(by_ctypes(status, "d1", "must be > 0"), b, status)
    else:
        raise AssertionError(status)
assert type(by_ctypes(7, "", "")).__name__ == "UnknownError"

# Each Rust error variant raises the class of its C status.
for variant, status, name in [("invalid_input", 1, "d1"), ("no_value", 2, ""), ("no_convergence", 3, "")]:
    try:
        po.raise_rust_error(variant, "d1", "bad")
    except po.FluidFittingsError as b:
        same(by_ctypes(status, name, "bad"), b, variant)
    else:
        raise AssertionError(variant)
print("OK")
"#;

#[test]
fn error_classes_match_the_ctypes_layer() -> Result<(), String> {
    let errors = common::repo_root()
        .join("python")
        .join("pyrmathfluidfittings")
        .join("_errors.py");
    assert!(common::read(&errors)?.contains("class FluidFittingsError(Exception):"));
    let out = common::run_python("classes", CLASSES)?;
    assert_eq!(out.trim(), "OK");
    Ok(())
}

#[test]
fn each_rust_error_maps_to_the_ctypes_class_for_its_status() -> Result<(), String> {
    let out = common::run_python("mapping", MAPPING)?;
    assert_eq!(out.trim(), "OK");
    Ok(())
}
