//! The pyo3 module `pyrmfluidfittings._native_pyo3`: the exception classes of the Python
//! package, with the names, bases, fields and status numbers of `pyrmfluidfittings/_errors.py`,
//! and the map from a core [`Error`] to the class that the ctypes layer raises for the same C
//! status, and every public function of the ctypes layer with the same names and parameters.

use pyo3::exceptions::{PyArithmeticError, PyException, PyOSError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyInt, PyTuple, PyType};
use ricemath_fluid_fittings as core_math;
use ricemath_fluid_fittings::{Error, Meter, Taps};

/// The full name of the module.
const MODULE: &str = "pyrmfluidfittings._native_pyo3";

/// The C status of an invalid argument (`RM_FLUIDFITTINGS_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// The C status of a result that is not finite (`RM_FLUIDFITTINGS_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// The C status of an iteration that did not converge (`RM_FLUIDFITTINGS_NO_CONVERGENCE`).
const NO_CONVERGENCE: i32 = 3;
/// The C status of a core error variant that this version does not know.
const UNKNOWN_ERROR: i32 = 6;

/// The subclasses of the base class, in the order of their C kind (kind 1 is first). The last
/// one is the fallback class for an unknown kind, as in `_errors.check`.
const KINDS: [(&str, &str); 6] = [
    ("InvalidInputError", "An input is outside its domain."),
    ("NoValueError", "The result is not finite."),
    ("NoConvergenceError", "The iteration did not converge."),
    ("NullPointerError", "An output pointer is null."),
    ("PanicError", "The native call panicked."),
    ("UnknownError", "The C library reported an unknown error."),
];

/// The name of the base class.
const BASE: &str = "FluidFittingsError";

/// The C status of a core error, without an argument position.
fn status_of(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => INVALID_INPUT,
        Error::NoValue { .. } => NO_VALUE,
        Error::NoConvergence { .. } => NO_CONVERGENCE,
        _ => UNKNOWN_ERROR,
    }
}

/// The name and the reason of a core error. A variant without a name has the empty name, as a
/// C detail with an empty field.
fn name_and_reason(e: &Error) -> (&'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", reason),
        _ => ("", "unknown error"),
    }
}

/// The name of the kind of a status, as `rm_fluidfittings_error_kind_name`.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "no_convergence",
        4 => "null_pointer",
        5 => "panic",
        6 => "unknown_error",
        _ => "unknown",
    }
}

/// The class name for a status: the kind selects the class, an unknown kind the fallback.
fn class_name(status: i32) -> &'static str {
    let kind = status & 255;
    let fallback = KINDS.last().map_or(BASE, |k| k.0);
    usize::try_from(kind)
        .ok()
        .and_then(|k| k.checked_sub(1))
        .and_then(|k| KINDS.get(k))
        .map_or(fallback, |k| k.0)
}

/// Makes the exception object for a status, with the fields of the ctypes class.
fn make_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<PyErr> {
    let module = PyModule::import(py, MODULE)?;
    let class = module.getattr(class_name(status))?;
    let kind = status & 255;
    let kind_label = kind_name(kind);
    let value = class.call1((format!("{kind_label}: {name}: {reason}"),))?;
    value.setattr("status", status)?;
    value.setattr("kind", kind)?;
    value.setattr("kind_name", kind_label)?;
    value.setattr("name", name)?;
    value.setattr("reason", reason)?;
    let position = if status >= 256 {
        Some((status >> 8) - 1)
    } else {
        None
    };
    value.setattr("position", position)?;
    Ok(PyErr::from_value(value))
}

/// Converts a core error to the Python exception that the ctypes layer raises for its status.
/// If the classes are not available, it is the error of the module import.
/// An invalid input carries the position of its named argument in `inputs`, as the C status.
fn to_pyerr(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (name, reason) = name_and_reason(e);
    let mut status = status_of(e);
    if let Error::InvalidInput { name, .. } = e {
        if let Some(p) = inputs
            .iter()
            .position(|n| n == name)
            .and_then(|p| i32::try_from(p).ok())
        {
            status = status.saturating_add(256_i32.saturating_mul(p.saturating_add(1)));
        }
    }
    make_error(py, status, name, reason).unwrap_or_else(|err| err)
}

/// Raises the exception for a nonzero C status with the field `name` and the `reason`.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(make_error(py, status, name, reason)?)
}

/// Raises the exception of the core error variant `variant` (`"invalid_input"`, `"no_value"` or
/// `"no_convergence"`) with the field `name` and the `reason`.
#[pyfunction]
fn raise_rust_error(py: Python<'_>, variant: &str, name: &str, reason: &str) -> PyResult<()> {
    let (name, reason) = (leak(name), leak(reason));
    let e = match variant {
        "invalid_input" => Error::InvalidInput { name, reason },
        "no_value" => Error::NoValue { reason },
        "no_convergence" => Error::NoConvergence { reason },
        _ => return Err(PyValueError::new_err(format!("unknown variant {variant}"))),
    };
    Err(to_pyerr(py, &e, &[]))
}

/// The core error holds static text; a test hook makes it from a short string.
fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

/// Makes a class with `type(name, bases, namespace)`.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    doc: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmfluidfittings._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.setattr("__name__", MODULE)?;
    let base = new_class(
        py,
        BASE,
        "A C failure with its kind, field, reason and optional numeric details.",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
    )?;
    m.add(BASE, &base)?;
    for (kind, (name, doc)) in KINDS.iter().enumerate() {
        let bases = match kind {
            0 => PyTuple::new(py, [base.clone(), py.get_type::<PyValueError>().into_any()])?,
            1 | 2 => PyTuple::new(
                py,
                [base.clone(), py.get_type::<PyArithmeticError>().into_any()],
            )?,
            _ => PyTuple::new(py, [base.clone()])?,
        };
        m.add(*name, new_class(py, name, doc, &bases)?)?;
    }
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_rust_error, m)?)?;
    Ok(())
}
