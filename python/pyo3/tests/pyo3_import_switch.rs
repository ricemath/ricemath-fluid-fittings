//! Scenarios of `python/tests/features/pyo3_import_switch.feature`.

mod common;

#[test]
fn package_imports_pyo3_when_present_else_ctypes() -> Result<(), String> {
    let present = common::run_python(
        "switch-present",
        r#"
import sys
sys.path.insert(0, sys.argv[1])
import pyrmathfluidfittings as p
from pyrmathfluidfittings import _native_pyo3 as n
for name in n.__all__:
    assert getattr(p, name) is getattr(n, name), name
assert p.expansion_sudden.__module__ == "pyrmathfluidfittings._native_pyo3"
assert "pyrmathfluidfittings._native" not in sys.modules
assert p.change_k_basis_ratio(1.0, 0.1, 0.2) == p.change_k_basis(1.0, 0.1, 0.2)
assert "pyrmathfluidfittings._native" not in sys.modules
assert "numpy" not in sys.modules
assert p.change_k_basis_ratio(1, 1, 2) == 16.0
assert p.change_k_basis_i64(1, 1, 2) == 16.0
for call in (p.change_k_basis_ratio, p.change_k_basis_i64):
    try:
        call(1, -1, 2)
    except p.InvalidInputError as error:
        assert error.status == 513
        assert error.name == "d1"
    else:
        raise AssertionError("a number form did not raise the selected backend's error")
print(" ".join(sorted(p.__all__)))
"#,
    )?;
    let hidden = common::run_python(
        "switch-hidden",
        r#"
import sys
sys.path.insert(0, sys.argv[1])
sys.modules["pyrmathfluidfittings._native_pyo3"] = None
import pyrmathfluidfittings as p
from pyrmathfluidfittings import _errors, _functions
for name, f in _functions.EXPORTS.items():
    assert getattr(p, name) is f, name
assert p.InvalidInputError is _errors.InvalidInputError
assert p.expansion_sudden.__module__ == "pyrmathfluidfittings._functions"
print(" ".join(sorted(p.__all__)))
"#,
    )?;
    assert_eq!(present, hidden, "the two layers export different names");
    assert!(present.contains("expansion_sudden_f32"));
    let init = common::read(
        &common::repo_root()
            .join("python")
            .join("pyrmathfluidfittings")
            .join("__init__.py"),
    )?;
    assert!(init.contains("from . import _native_pyo3"));
    Ok(())
}
