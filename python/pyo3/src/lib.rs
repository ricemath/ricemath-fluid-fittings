//! The pyo3 module `pyrmathfluidfittings._native_pyo3`: the exception classes of the Python
//! package, with the names, bases, fields and status numbers of `pyrmathfluidfittings/_errors.py`,
//! and the map from a core [`Error`] to the class that the ctypes layer raises for the same C
//! status, and every public function of the ctypes layer with the same names and parameters.

mod keep;

use pyo3::exceptions::{PyArithmeticError, PyException, PyOSError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyInt, PyTuple, PyType};
use ricemath_fluid_fittings as core_math;
use ricemath_fluid_fittings::{Error, Meter, Taps};

/// The full name of the module.
const MODULE: &str = "pyrmathfluidfittings._native_pyo3";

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

/// The module `pyrmathfluidfittings._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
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
    m.add(
        "LibraryNotFoundError",
        new_class(
            py,
            "LibraryNotFoundError",
            "The configured library could not be loaded.",
            &PyTuple::new(py, [py.get_type::<PyOSError>()])?,
        )?,
    )?;
    m.add("__version__", core_math::VERSION)?;
    let mut public: Vec<&str> = vec!["LibraryNotFoundError", "__version__", BASE];
    public.extend(KINDS.iter().map(|k| k.0));
    public.extend(add_functions(m)?);
    m.add("__all__", public)?;
    Ok(())
}

/// A selector argument (`meter`, `taps`) as the ctypes layer passes it: `int(value)`, then the
/// low 32 bits as a C `int32_t`.
fn selector(value: &Bound<'_, PyAny>) -> PyResult<i32> {
    let int = value.py().get_type::<PyInt>().call1((value,))?;
    let low: u32 = int.call_method1("__and__", (0xFFFF_FFFF_u32,))?.extract()?;
    Ok(i32::from_ne_bytes(low.to_ne_bytes()))
}

/// The taps of a code, as the C library maps it.
fn taps_of(code: i32) -> Result<Taps, Error> {
    match code {
        0 => Ok(Taps::Corner),
        1 => Ok(Taps::Flange),
        2 => Ok(Taps::DAndHalfD),
        _ => Err(Error::InvalidInput {
            name: "taps",
            reason: "must be 0 (corner), 1 (flange) or 2 (D and D/2)",
        }),
    }
}

/// The meter of a code, as the C library maps it.
fn meter_of(code: i32) -> Result<Meter, Error> {
    match code {
        0..=2 => Ok(Meter::Orifice(taps_of(code)?)),
        3 => Ok(Meter::Isa1932Nozzle),
        4 => Ok(Meter::LongRadiusNozzle),
        5 => Ok(Meter::VenturiNozzle),
        _ => Err(Error::InvalidInput {
            name: "meter",
            reason: "must be 0 to 5",
        }),
    }
}

/// One f64 and one f32 function per row, with the parameter names of the ctypes layer and no
/// defaults. The pure math runs with the GIL released (`Python::detach`, the `allow_threads`
/// of pyo3 before 0.26): it has no Python callback.
macro_rules! scalars {
    ($($name:ident, $name32:ident, $path:path, ($($a:ident),*);)*) => {
        $(
            scalars!(@one $name, f64, $path, ($($a),*));
            scalars!(@one $name32, f32, $path, ($($a),*));
        )*
        /// Adds the scalar functions to the module and returns their names.
        fn add_scalars(m: &Bound<'_, PyModule>) -> PyResult<Vec<&'static str>> {
            $(
                m.add_function(wrap_pyfunction!($name, m)?)?;
                m.add_function(wrap_pyfunction!($name32, m)?)?;
            )*
            Ok(vec![$(stringify!($name), stringify!($name32)),*])
        }
    };
    (@one $name:ident, $t:ty, $path:path, ($($a:ident),*)) => {
        #[doc = concat!("Call ", stringify!($name), "(", stringify!($($a),*), "); SI units, angles in degrees.")]
        #[pyfunction]
        #[pyo3(signature = ($($a),*))]
        fn $name(py: Python<'_>, $($a: $t),*) -> PyResult<$t> {
            py.detach(|| $path($($a),*))
                .map_err(|e| to_pyerr(py, &e, &[$(stringify!($a)),*]))
        }
    };
}

/// One f64 and one f32 function without arguments and without an error.
macro_rules! constants {
    ($($name:ident, $name32:ident, $path:path;)*) => {
        $(
            #[doc = concat!("Call ", stringify!($name), "(); SI units, angles in degrees.")]
            #[pyfunction]
            #[pyo3(signature = ())]
            fn $name(py: Python<'_>) -> f64 {
                py.detach(|| -> f64 { $path() })
            }
            #[doc = concat!("Call ", stringify!($name32), "(); SI units, angles in degrees.")]
            #[pyfunction]
            #[pyo3(signature = ())]
            fn $name32(py: Python<'_>) -> f32 {
                py.detach(|| -> f32 { $path() })
            }
        )*
        /// Adds the functions without arguments and returns their names.
        fn add_constants(m: &Bound<'_, PyModule>) -> PyResult<Vec<&'static str>> {
            $(
                m.add_function(wrap_pyfunction!($name, m)?)?;
                m.add_function(wrap_pyfunction!($name32, m)?)?;
            )*
            Ok(vec![$(stringify!($name), stringify!($name32)),*])
        }
    };
}

/// One function with a selector argument: `taps` last or `meter` first.
macro_rules! selectors {
    ($($name:ident, $t:ty, $path:path, $conv:ident, ($($pre:ident),*), ($($a:ident),*), ($($post:ident),*);)*) => {
        $(
            #[doc = concat!("Call ", stringify!($name), "(", stringify!($($pre,)* $($a),* $(,$post)*), "); SI units.")]
            #[pyfunction]
            #[pyo3(signature = ($($pre,)* $($a),* $(,$post)*))]
            fn $name(
                py: Python<'_>,
                $($pre: &Bound<'_, PyAny>,)*
                $($a: $t,)*
                $($post: &Bound<'_, PyAny>,)*
            ) -> PyResult<$t> {
                $(let $pre = selector($pre)?;)*
                $(let $post = selector($post)?;)*
                let names = [$(stringify!($pre),)* $(stringify!($a)),* $(, stringify!($post))*];
                py.detach(|| $path($($conv($pre)?,)* $($a),* $(, $conv($post)?)*))
                    .map_err(|e| to_pyerr(py, &e, &names))
            }
        )*
        /// Adds the functions with a selector argument and returns their names.
        fn add_selectors(m: &Bound<'_, PyModule>) -> PyResult<Vec<&'static str>> {
            $(m.add_function(wrap_pyfunction!($name, m)?)?;)*
            Ok(vec![$(stringify!($name)),*])
        }
    };
}

// Grouped by source module.
#[rustfmt::skip]
scalars! {
    // basis
    change_k_basis, change_k_basis_f32, core_math::basis::change_k_basis, (k1, d1, d2);
    pressure_drop, pressure_drop_f32, core_math::basis::pressure_drop, (k, rho, v);
    k_from_pressure_drop, k_from_pressure_drop_f32, core_math::basis::k_from_pressure_drop, (dp, rho, v);
    // bend
    bend_rounded, bend_rounded_f32, core_math::bend::bend_rounded, (d, rc, angle, fd);
    bend_miter, bend_miter_f32, core_math::bend::bend_miter, (angle);
    // contraction
    contraction_sudden, contraction_sudden_f32, core_math::contraction::contraction_sudden, (d1, d2);
    contraction_rounded, contraction_rounded_f32, core_math::contraction::contraction_rounded, (d1, d2, rc);
    contraction_conical, contraction_conical_f32, core_math::contraction::contraction_conical, (d1, d2, angle, fd);
    contraction_beveled, contraction_beveled_f32, core_math::contraction::contraction_beveled, (d1, d2, l, angle);
    // diffuser
    diffuser_conical, diffuser_conical_f32, core_math::diffuser::diffuser_conical, (d1, d2, angle, fd);
    diffuser_curved, diffuser_curved_f32, core_math::diffuser::diffuser_curved, (d1, d2, l);
    diffuser_pipe_reducer, diffuser_pipe_reducer_f32, core_math::diffuser::diffuser_pipe_reducer, (d1, d2, l, fd1, fd2);
    // entrance
    entrance_rounded, entrance_rounded_f32, core_math::entrance::entrance_rounded, (d, rc);
    entrance_angled, entrance_angled_f32, core_math::entrance::entrance_angled, (angle);
    entrance_beveled, entrance_beveled_f32, core_math::entrance::entrance_beveled, (d, l, angle);
    entrance_beveled_orifice, entrance_beveled_orifice_f32, core_math::entrance::entrance_beveled_orifice, (d, d_o, l, angle);
    entrance_distance, entrance_distance_f32, core_math::entrance::entrance_distance, (d, t);
    // expansion
    expansion_sudden, expansion_sudden_f32, core_math::expansion::expansion_sudden, (d1, d2);
    // nozzle
    isa_1932_nozzle_coefficient, isa_1932_nozzle_coefficient_f32, core_math::nozzle::isa_1932_nozzle_coefficient, (d, d_o, re_d);
    long_radius_nozzle_coefficient, long_radius_nozzle_coefficient_f32, core_math::nozzle::long_radius_nozzle_coefficient, (d, d_o, re_d);
    venturi_nozzle_coefficient, venturi_nozzle_coefficient_f32, core_math::nozzle::venturi_nozzle_coefficient, (d, d_o);
    nozzle_expansibility, nozzle_expansibility_f32, core_math::nozzle::nozzle_expansibility, (d, d_o, p1, p2, kappa);
    // orifice
    orifice_expansibility, orifice_expansibility_f32, core_math::orifice::orifice_expansibility, (d, d_o, p1, p2, kappa);
    orifice_pressure_loss, orifice_pressure_loss_f32, core_math::orifice::orifice_pressure_loss, (d, d_o, c, dp);
    orifice_loss_coefficient, orifice_loss_coefficient_f32, core_math::orifice::orifice_loss_coefficient, (d, d_o, c);
    orifice_quarter_circle_coefficient, orifice_quarter_circle_coefficient_f32, core_math::orifice::orifice_quarter_circle_coefficient, (d, d_o);
    orifice_coefficient_from_loss, orifice_coefficient_from_loss_f32, core_math::orifice::orifice_coefficient_from_loss, (d, d_o, k);
    // valve
    cv_to_kv, cv_to_kv_f32, core_math::valve::cv_to_kv, (cv);
    kv_to_cv, kv_to_cv_f32, core_math::valve::kv_to_cv, (kv);
    k_to_kv, k_to_kv_f32, core_math::valve::k_to_kv, (k, d);
    kv_to_k, kv_to_k_f32, core_math::valve::kv_to_k, (kv, d);
    k_to_cv, k_to_cv_f32, core_math::valve::k_to_cv, (k, d);
    cv_to_k, cv_to_k_f32, core_math::valve::cv_to_k, (cv, d);
}

// entrance
#[rustfmt::skip]
constants! {
    entrance_sharp, entrance_sharp_f32, core_math::entrance::entrance_sharp;
    exit_normal, exit_normal_f32, core_math::entrance::exit_normal;
}

// orifice and flow
#[rustfmt::skip]
selectors! {
    orifice_coefficient, f64, core_math::orifice::orifice_coefficient, taps_of, (), (d, d_o, re_d), (taps);
    orifice_coefficient_f32, f32, core_math::orifice::orifice_coefficient, taps_of, (), (d, d_o, re_d), (taps);
    mass_flow, f64, core_math::flow::mass_flow, meter_of, (meter), (d, d_o, dp, rho, mu, epsilon), ();
    mass_flow_f32, f32, core_math::flow::mass_flow, meter_of, (meter), (d, d_o, dp, rho, mu, epsilon), ();
    differential_pressure, f64, core_math::flow::differential_pressure, meter_of, (meter), (d, d_o, qm, rho, mu, epsilon), ();
    differential_pressure_f32, f32, core_math::flow::differential_pressure, meter_of, (meter), (d, d_o, qm, rho, mu, epsilon), ();
}

/// Adds every public function of the ctypes layer and returns their names.
fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<Vec<&'static str>> {
    let mut names = add_scalars(m)?;
    names.extend(add_constants(m)?);
    names.extend(add_selectors(m)?);
    Ok(names)
}
