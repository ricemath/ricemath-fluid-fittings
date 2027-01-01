//! A thin C layer over `ricemath-fluid-fittings`. It has no formula of its own: each C function
//! calls the core function with the same arguments, returns an `int32_t` status code and writes
//! its value through an out pointer. The code is 0, or `kind + 256 * (k + 1)` where `k` is the
//! 0-based position of the named argument. The library keeps no state. Without the feature `std`
//! it is `no_std`.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_fluid_fittings::{Error, Meter, Taps};
pub mod measured;
#[rustfmt::skip]
mod forms;
pub use forms::*;
mod propagate;
mod uncertain;
pub use propagate::*;
pub use uncertain::rm_fluid_fittings_note_text;

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_FLUIDFITTINGS_OK: i32 = 0;
/// An argument is invalid (`Error::InvalidInput`).
pub const RM_FLUIDFITTINGS_INVALID_INPUT: i32 = 1;
/// The result is not a finite value (`Error::NoValue`).
pub const RM_FLUIDFITTINGS_NO_VALUE: i32 = 2;
/// An iteration did not converge (`Error::NoConvergence`).
pub const RM_FLUIDFITTINGS_NO_CONVERGENCE: i32 = 3;
/// The out pointer is null.
pub const RM_FLUIDFITTINGS_NULL_POINTER: i32 = 4;
/// The core call panicked.
pub const RM_FLUIDFITTINGS_PANIC: i32 = 5;
/// An error variant this version does not know.
pub const RM_FLUIDFITTINGS_UNKNOWN_ERROR: i32 = 6;

fn with_position(kind: i32, position: Option<usize>) -> i32 {
    match position.and_then(|p| i32::try_from(p).ok()) {
        Some(p) => kind.saturating_add(256_i32.saturating_mul(p.saturating_add(1))),
        None => kind,
    }
}

/// Status code of a core error: kind plus 256 times (position of the named argument in
/// `inputs` plus 1), or the kind alone.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => with_position(
            RM_FLUIDFITTINGS_INVALID_INPUT,
            inputs.iter().position(|n| n == name),
        ),
        Error::NoValue { .. } => RM_FLUIDFITTINGS_NO_VALUE,
        Error::NoConvergence { .. } => RM_FLUIDFITTINGS_NO_CONVERGENCE,
        _ => RM_FLUIDFITTINGS_UNKNOWN_ERROR,
    }
}

#[cfg(feature = "std")]
fn call<T>(f: impl FnOnce() -> Result<T, Error>) -> Result<Result<T, Error>, ()> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| ())
}

#[cfg(not(feature = "std"))]
fn call<T>(f: impl FnOnce() -> Result<T, Error>) -> Result<Result<T, Error>, ()> {
    Ok(f())
}

/// Bit of `set`: `expected` is valid.
pub const RM_FLUIDFITTINGS_DETAIL_EXPECTED: u32 = 1;
/// Bit of `set`: `found` is valid.
pub const RM_FLUIDFITTINGS_DETAIL_FOUND: u32 = 2;
/// Bit of `set`: `index` is valid.
pub const RM_FLUIDFITTINGS_DETAIL_INDEX: u32 = 4;
/// Bit of `set`: `expected_value` is valid.
pub const RM_FLUIDFITTINGS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit of `set`: `found_value` is valid.
pub const RM_FLUIDFITTINGS_DETAIL_FOUND_VALUE: u32 = 16;

/// The caller-owned detail of one failed call. The library keeps no copy.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmFluidfittingsErrorDetail {
    /// The status code, as returned by the function.
    pub code: i32,
    /// The bits of the numbers that are valid (`RM_FLUIDFITTINGS_DETAIL_*`).
    pub set: u32,
    /// An expected count or size; valid if its bit is set, else 0.
    pub expected: u64,
    /// A found count or size; valid if its bit is set, else 0.
    pub found: u64,
    /// A position; valid if its bit is set, else 0.
    pub index: u64,
    /// An expected value; valid if its bit is set, else 0.
    pub expected_value: f64,
    /// A found value; valid if its bit is set, else 0.
    pub found_value: f64,
    /// The core name of the argument, UTF-8, 0 at the end; empty if none.
    pub field: [c_char; 32],
    /// The reason, UTF-8, 0 at the end; empty if none.
    pub reason: [c_char; 128],
}

const ZERO_DETAIL: RmFluidfittingsErrorDetail = RmFluidfittingsErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

/// A small error value: the code, the core name of the argument and the reason.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// The fault of a core error. Its code is `error_code(e, inputs)`.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

fn copy_text(dst: &mut [c_char], text: &str) {
    let mut end = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    let bytes = text.as_bytes().get(..end).unwrap_or_default();
    for (d, b) in dst.iter_mut().zip(bytes) {
        *d = c_char::from_ne_bytes([*b]);
    }
}

impl Fault {
    /// The detail struct of this fault: all zero except the code and the two texts.
    #[must_use]
    pub fn detail(&self) -> RmFluidfittingsErrorDetail {
        let mut d = ZERO_DETAIL;
        d.code = self.code;
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}

/// Writes the detail once (if `detail` is not null) and returns the code.
fn finish(result: Result<(), Fault>, detail: *mut RmFluidfittingsErrorDetail) -> i32 {
    let (code, d) = match result {
        Ok(()) => (RM_FLUIDFITTINGS_OK, ZERO_DETAIL),
        Err(f) => (f.code, f.detail()),
    };
    if !detail.is_null() {
        // SAFETY: `detail` is not null and the caller promises it is aligned and writable.
        unsafe { detail.write(d) };
    }
    code
}

/// Shared body of every exported function.
///
/// # Safety
/// `out` and `detail` must each be null or aligned and writable for one value.
unsafe fn run<T>(
    out: *mut T,
    names: &[&str],
    detail: *mut RmFluidfittingsErrorDetail,
    f: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    let result = if out.is_null() {
        Err(Fault {
            code: with_position(RM_FLUIDFITTINGS_NULL_POINTER, Some(names.len())),
            field: "out",
            reason: "the pointer is null",
        })
    } else {
        match call(f) {
            Err(()) => Err(Fault {
                code: RM_FLUIDFITTINGS_PANIC,
                field: "",
                reason: "the library had an internal error",
            }),
            Ok(Err(e)) => Err(fault_of(&e, names)),
            Ok(Ok(v)) => {
                // SAFETY: `out` is not null and the caller promises it is aligned and writable.
                unsafe { out.write(v) };
                Ok(())
            }
        }
    };
    finish(result, detail)
}

macro_rules! export {
    ($doc:literal, $name:ident, $t:ty, $path:path, ($($a:ident),*)) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value. `detail` is null, or
        /// aligned and valid for a write of one struct, and it does not overlap another
        /// argument. The library does not check overlap. A thread or task uses its own struct
        /// for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $t,)+ out: *mut $t, detail: *mut RmFluidfittingsErrorDetail) -> i32 {
            // SAFETY: the contract of `out` and `detail` is the contract of this function.
            unsafe { run(out, &[$(stringify!($a)),*], detail, || $path($($a),*)) }
        }
    };
}

macro_rules! f1 {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $a:ident) => {
        export!($doc, $n, f64, $p, ($a));
        export!($doc, $n32, f32, $p, ($a));
    };
}
macro_rules! f2 {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $a:ident, $b:ident) => {
        export!($doc, $n, f64, $p, ($a, $b));
        export!($doc, $n32, f32, $p, ($a, $b));
    };
}
macro_rules! f3 {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $a:ident, $b:ident, $c:ident) => {
        export!($doc, $n, f64, $p, ($a, $b, $c));
        export!($doc, $n32, f32, $p, ($a, $b, $c));
    };
}

#[rustfmt::skip]
f1!("Kv from Cv; m^3/h.", rm_fluidfittings_cv_to_kv, rm_fluidfittings_cv_to_kv_f32, ricemath_fluid_fittings::valve::cv_to_kv, cv);
#[rustfmt::skip]
f1!("Cv from Kv; US gal/min.", rm_fluidfittings_kv_to_cv, rm_fluidfittings_kv_to_cv_f32, ricemath_fluid_fittings::valve::kv_to_cv, kv);
#[rustfmt::skip]
f2!("Kv from K and the pipe diameter; m^3/h.", rm_fluidfittings_k_to_kv, rm_fluidfittings_k_to_kv_f32, ricemath_fluid_fittings::valve::k_to_kv, k, d);
#[rustfmt::skip]
f2!("K from Kv and the pipe diameter; dimensionless K.", rm_fluidfittings_kv_to_k, rm_fluidfittings_kv_to_k_f32, ricemath_fluid_fittings::valve::kv_to_k, kv, d);
#[rustfmt::skip]
f2!("Cv from K and the pipe diameter; US gal/min.", rm_fluidfittings_k_to_cv, rm_fluidfittings_k_to_cv_f32, ricemath_fluid_fittings::valve::k_to_cv, k, d);
#[rustfmt::skip]
f2!("K from Cv and the pipe diameter; dimensionless K.", rm_fluidfittings_cv_to_k, rm_fluidfittings_cv_to_k_f32, ricemath_fluid_fittings::valve::cv_to_k, cv, d);
#[rustfmt::skip]
f3!("K on a new diameter basis; dimensionless K.", rm_fluidfittings_change_k_basis, rm_fluidfittings_change_k_basis_f32, ricemath_fluid_fittings::basis::change_k_basis, k1, d1, d2);
#[rustfmt::skip]
f3!("Pressure drop from K, density and velocity; Pa.", rm_fluidfittings_pressure_drop, rm_fluidfittings_pressure_drop_f32, ricemath_fluid_fittings::basis::pressure_drop, k, rho, v);
#[rustfmt::skip]
f3!("K from pressure drop, density and velocity; dimensionless K.", rm_fluidfittings_k_from_pressure_drop, rm_fluidfittings_k_from_pressure_drop_f32, ricemath_fluid_fittings::basis::k_from_pressure_drop, dp, rho, v);
#[rustfmt::skip]
f2!("K of a sudden expansion from inlet and outlet diameters; dimensionless K.", rm_fluidfittings_expansion_sudden, rm_fluidfittings_expansion_sudden_f32, ricemath_fluid_fittings::expansion::expansion_sudden, d1, d2);

/// Code of the taps `Corner`.
pub const RM_FLUIDFITTINGS_TAPS_CORNER: i32 = 0;
/// Code of the taps `Flange`.
pub const RM_FLUIDFITTINGS_TAPS_FLANGE: i32 = 1;
/// Code of the taps `DAndHalfD`.
pub const RM_FLUIDFITTINGS_TAPS_D_AND_HALF_D: i32 = 2;
/// Code of the meter orifice plate with corner taps.
pub const RM_FLUIDFITTINGS_METER_ORIFICE_CORNER: i32 = 0;
/// Code of the meter orifice plate with flange taps.
pub const RM_FLUIDFITTINGS_METER_ORIFICE_FLANGE: i32 = 1;
/// Code of the meter orifice plate with D and D/2 taps.
pub const RM_FLUIDFITTINGS_METER_ORIFICE_D_AND_HALF_D: i32 = 2;
/// Code of the meter ISA 1932 nozzle.
pub const RM_FLUIDFITTINGS_METER_ISA_1932_NOZZLE: i32 = 3;
/// Code of the meter long radius nozzle.
pub const RM_FLUIDFITTINGS_METER_LONG_RADIUS_NOZZLE: i32 = 4;
/// Code of the meter venturi nozzle.
pub const RM_FLUIDFITTINGS_METER_VENTURI_NOZZLE: i32 = 5;

/// The taps of a code (`RM_FLUIDFITTINGS_TAPS_*`).
///
/// # Errors
/// `Error::InvalidInput` for the name `taps` if the code is not 0, 1 or 2.
pub fn taps_of(code: i32) -> Result<Taps, Error> {
    match code {
        RM_FLUIDFITTINGS_TAPS_CORNER => Ok(Taps::Corner),
        RM_FLUIDFITTINGS_TAPS_FLANGE => Ok(Taps::Flange),
        RM_FLUIDFITTINGS_TAPS_D_AND_HALF_D => Ok(Taps::DAndHalfD),
        _ => Err(Error::InvalidInput {
            name: "taps",
            reason: "must be 0 (corner), 1 (flange) or 2 (D and D/2)",
        }),
    }
}

/// The meter of a code (`RM_FLUIDFITTINGS_METER_*`).
///
/// # Errors
/// `Error::InvalidInput` for the name `meter` if the code is not 0 to 5.
pub fn meter_of(code: i32) -> Result<Meter, Error> {
    match code {
        0..=2 => Ok(Meter::Orifice(taps_of(code)?)),
        RM_FLUIDFITTINGS_METER_ISA_1932_NOZZLE => Ok(Meter::Isa1932Nozzle),
        RM_FLUIDFITTINGS_METER_LONG_RADIUS_NOZZLE => Ok(Meter::LongRadiusNozzle),
        RM_FLUIDFITTINGS_METER_VENTURI_NOZZLE => Ok(Meter::VenturiNozzle),
        _ => Err(Error::InvalidInput {
            name: "meter",
            reason: "must be 0 to 5",
        }),
    }
}

/// Like `export!`, with typed arguments and a body that returns a `Result`.
macro_rules! export_with {
    ($doc:literal, $name:ident, $t:ty, ($($a:ident: $at:ty),*), ($($nm:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value. `detail` is null, or
        /// aligned and valid for a write of one struct, and it does not overlap another
        /// argument. The library does not check overlap. A thread or task uses its own struct
        /// for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $at,)* out: *mut $t, detail: *mut RmFluidfittingsErrorDetail) -> i32 {
            // SAFETY: the contract of `out` and `detail` is the contract of this function.
            unsafe { run(out, &[$(stringify!($nm)),*], detail, || $body) }
        }
    };
}

macro_rules! f0 {
    ($doc:literal, $n:ident, $n32:ident, $p:path) => {
        export_with!($doc, $n, f64, (), (), Ok($p()));
        export_with!($doc, $n32, f32, (), (), Ok($p()));
    };
}
macro_rules! f4 {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $a:ident, $b:ident, $c:ident, $d:ident) => {
        export!($doc, $n, f64, $p, ($a, $b, $c, $d));
        export!($doc, $n32, f32, $p, ($a, $b, $c, $d));
    };
}
macro_rules! f5 {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident) => {
        export!($doc, $n, f64, $p, ($a, $b, $c, $d, $e));
        export!($doc, $n32, f32, $p, ($a, $b, $c, $d, $e));
    };
}
macro_rules! taps {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $a:ident, $b:ident, $c:ident, $k:ident) => {
        export_with!($doc, $n, f64, ($a: f64, $b: f64, $c: f64, $k: i32), ($a, $b, $c, $k), $p($a, $b, $c, taps_of($k)?));
        export_with!($doc, $n32, f32, ($a: f32, $b: f32, $c: f32, $k: i32), ($a, $b, $c, $k), $p($a, $b, $c, taps_of($k)?));
    };
}
macro_rules! meter {
    ($doc:literal, $n:ident, $n32:ident, $p:path, $m:ident, $a:ident, $b:ident, $c:ident, $d:ident, $e:ident, $f:ident) => {
        export_with!($doc, $n, f64, ($m: i32, $a: f64, $b: f64, $c: f64, $d: f64, $e: f64, $f: f64), ($m, $a, $b, $c, $d, $e, $f), $p(meter_of($m)?, $a, $b, $c, $d, $e, $f));
        export_with!($doc, $n32, f32, ($m: i32, $a: f32, $b: f32, $c: f32, $d: f32, $e: f32, $f: f32), ($m, $a, $b, $c, $d, $e, $f), $p(meter_of($m)?, $a, $b, $c, $d, $e, $f));
    };
}

#[rustfmt::skip]
f0!("K of a sharp entrance; dimensionless K.", rm_fluidfittings_entrance_sharp, rm_fluidfittings_entrance_sharp_f32, ricemath_fluid_fittings::entrance::entrance_sharp);
#[rustfmt::skip]
f0!("K of a normal exit; dimensionless K.", rm_fluidfittings_exit_normal, rm_fluidfittings_exit_normal_f32, ricemath_fluid_fittings::entrance::exit_normal);
#[rustfmt::skip]
f2!("K of a rounded entrance; dimensionless K.", rm_fluidfittings_entrance_rounded, rm_fluidfittings_entrance_rounded_f32, ricemath_fluid_fittings::entrance::entrance_rounded, d, rc);
#[rustfmt::skip]
f1!("K of an angled entrance; dimensionless K. The angle is in degrees.", rm_fluidfittings_entrance_angled, rm_fluidfittings_entrance_angled_f32, ricemath_fluid_fittings::entrance::entrance_angled, angle);
#[rustfmt::skip]
f3!("K of a beveled entrance; dimensionless K. The angle is in degrees.", rm_fluidfittings_entrance_beveled, rm_fluidfittings_entrance_beveled_f32, ricemath_fluid_fittings::entrance::entrance_beveled, d, l, angle);
#[rustfmt::skip]
f2!("K of an entrance with a protruding pipe; dimensionless K.", rm_fluidfittings_entrance_distance, rm_fluidfittings_entrance_distance_f32, ricemath_fluid_fittings::entrance::entrance_distance, d, t);
#[rustfmt::skip]
f2!("K of a sudden contraction; dimensionless K.", rm_fluidfittings_contraction_sudden, rm_fluidfittings_contraction_sudden_f32, ricemath_fluid_fittings::contraction::contraction_sudden, d1, d2);
#[rustfmt::skip]
f3!("K of a rounded contraction; dimensionless K.", rm_fluidfittings_contraction_rounded, rm_fluidfittings_contraction_rounded_f32, ricemath_fluid_fittings::contraction::contraction_rounded, d1, d2, rc);
#[rustfmt::skip]
f4!("K of a conical contraction; dimensionless K. The angle is in degrees.", rm_fluidfittings_contraction_conical, rm_fluidfittings_contraction_conical_f32, ricemath_fluid_fittings::contraction::contraction_conical, d1, d2, angle, fd);
#[rustfmt::skip]
f4!("K of a conical diffuser; dimensionless K. The angle is in degrees.", rm_fluidfittings_diffuser_conical, rm_fluidfittings_diffuser_conical_f32, ricemath_fluid_fittings::diffuser::diffuser_conical, d1, d2, angle, fd);
#[rustfmt::skip]
f4!("K of a rounded bend; dimensionless K. The angle is in degrees.", rm_fluidfittings_bend_rounded, rm_fluidfittings_bend_rounded_f32, ricemath_fluid_fittings::bend::bend_rounded, d, rc, angle, fd);
#[rustfmt::skip]
f1!("K of a miter bend; dimensionless K. The angle is in degrees.", rm_fluidfittings_bend_miter, rm_fluidfittings_bend_miter_f32, ricemath_fluid_fittings::bend::bend_miter, angle);
#[rustfmt::skip]
f5!("Expansibility of an orifice plate; dimensionless epsilon.", rm_fluidfittings_orifice_expansibility, rm_fluidfittings_orifice_expansibility_f32, ricemath_fluid_fittings::orifice::orifice_expansibility, d, d_o, p1, p2, kappa);
#[rustfmt::skip]
f4!("Permanent pressure loss of an orifice plate; Pa.", rm_fluidfittings_orifice_pressure_loss, rm_fluidfittings_orifice_pressure_loss_f32, ricemath_fluid_fittings::orifice::orifice_pressure_loss, d, d_o, c, dp);
#[rustfmt::skip]
f3!("Loss coefficient of an orifice plate; dimensionless K.", rm_fluidfittings_orifice_loss_coefficient, rm_fluidfittings_orifice_loss_coefficient_f32, ricemath_fluid_fittings::orifice::orifice_loss_coefficient, d, d_o, c);
#[rustfmt::skip]
f3!("Discharge coefficient of an ISA 1932 nozzle; dimensionless C.", rm_fluidfittings_isa_1932_nozzle_coefficient, rm_fluidfittings_isa_1932_nozzle_coefficient_f32, ricemath_fluid_fittings::nozzle::isa_1932_nozzle_coefficient, d, d_o, re_d);
#[rustfmt::skip]
f3!("Discharge coefficient of a long radius nozzle; dimensionless C.", rm_fluidfittings_long_radius_nozzle_coefficient, rm_fluidfittings_long_radius_nozzle_coefficient_f32, ricemath_fluid_fittings::nozzle::long_radius_nozzle_coefficient, d, d_o, re_d);
#[rustfmt::skip]
f2!("Discharge coefficient of a venturi nozzle; dimensionless C.", rm_fluidfittings_venturi_nozzle_coefficient, rm_fluidfittings_venturi_nozzle_coefficient_f32, ricemath_fluid_fittings::nozzle::venturi_nozzle_coefficient, d, d_o);
#[rustfmt::skip]
f5!("Expansibility of a nozzle; dimensionless epsilon.", rm_fluidfittings_nozzle_expansibility, rm_fluidfittings_nozzle_expansibility_f32, ricemath_fluid_fittings::nozzle::nozzle_expansibility, d, d_o, p1, p2, kappa);
#[rustfmt::skip]
taps!("Discharge coefficient of an orifice plate; dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2).", rm_fluidfittings_orifice_coefficient, rm_fluidfittings_orifice_coefficient_f32, ricemath_fluid_fittings::orifice::orifice_coefficient, d, d_o, re_d, taps);
#[rustfmt::skip]
meter!("Mass flow of a meter from the pressure difference; kg/s. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`).", rm_fluidfittings_mass_flow, rm_fluidfittings_mass_flow_f32, ricemath_fluid_fittings::flow::mass_flow, meter, d, d_o, dp, rho, mu, epsilon);
#[rustfmt::skip]
meter!("Pressure difference of a meter from the mass flow; Pa. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`).", rm_fluidfittings_differential_pressure, rm_fluidfittings_differential_pressure_f32, ricemath_fluid_fittings::flow::differential_pressure, meter, d, d_o, qm, rho, mu, epsilon);

#[rustfmt::skip]
f4!("K of contraction beveled; dimensionless K.", rm_fluidfittings_contraction_beveled, rm_fluidfittings_contraction_beveled_f32, ricemath_fluid_fittings::contraction::contraction_beveled, d1, d2, l, angle);
#[rustfmt::skip]
f3!("K of diffuser curved; dimensionless K.", rm_fluidfittings_diffuser_curved, rm_fluidfittings_diffuser_curved_f32, ricemath_fluid_fittings::diffuser::diffuser_curved, d1, d2, l);
#[rustfmt::skip]
f5!("K of diffuser pipe reducer; dimensionless K.", rm_fluidfittings_diffuser_pipe_reducer, rm_fluidfittings_diffuser_pipe_reducer_f32, ricemath_fluid_fittings::diffuser::diffuser_pipe_reducer, d1, d2, l, fd1, fd2);
#[rustfmt::skip]
f4!("K of entrance beveled orifice; dimensionless K.", rm_fluidfittings_entrance_beveled_orifice, rm_fluidfittings_entrance_beveled_orifice_f32, ricemath_fluid_fittings::entrance::entrance_beveled_orifice, d, d_o, l, angle);
#[rustfmt::skip]
f2!("Discharge coefficient of a quarter-circle orifice; dimensionless C.", rm_fluidfittings_orifice_quarter_circle_coefficient, rm_fluidfittings_orifice_quarter_circle_coefficient_f32, ricemath_fluid_fittings::orifice::orifice_quarter_circle_coefficient, d, d_o);
#[rustfmt::skip]
f3!("Discharge coefficient of an orifice plate from its loss coefficient; dimensionless C.", rm_fluidfittings_orifice_coefficient_from_loss, rm_fluidfittings_orifice_coefficient_from_loss_f32, ricemath_fluid_fittings::orifice::orifice_coefficient_from_loss, d, d_o, k);

/// The kind of a status code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the kind of a status code, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

const VERSION_LEN: usize = ricemath_fluid_fittings::VERSION.len() + 1;
static VERSION_C: [u8; VERSION_LEN] = {
    let mut rest = ricemath_fluid_fittings::VERSION.as_bytes();
    let mut a = [0_u8; VERSION_LEN];
    let mut dst: &mut [u8] = &mut a;
    while let ([b, r @ ..], [d, dr @ ..]) = (rest, dst) {
        *d = *b;
        rest = r;
        dst = dr;
    }
    a
};

/// The version of the core crate, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidfittings_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    #[cfg(not(feature = "std"))]
    extern crate std;

    use super::*;
    use core::ffi::CStr;
    use ricemath_fluid_fittings as core_crate;

    #[test]
    fn version_storage_includes_the_final_nul() {
        // Check the storage bound before reading: a C string scan alone can read
        // past an unterminated array and happen to find zero in adjacent memory.
        assert_eq!(VERSION_C.len(), core_crate::VERSION.len() + 1);
        assert_eq!(VERSION_C.last(), Some(&0));
        assert_eq!(
            VERSION_C.get(..core_crate::VERSION.len()),
            Some(core_crate::VERSION.as_bytes())
        );
        let exported = rm_fluidfittings_version();
        assert_eq!(exported, VERSION_C.as_ptr().cast());
        // SAFETY: the checked storage has the version bytes followed by a nul.
        let version = unsafe { CStr::from_ptr(exported) };
        assert_eq!(version.to_bytes(), core_crate::VERSION.as_bytes());
    }

    #[test]
    fn text_copy_zero_short_and_exact_buffers() {
        for (input, expected) in [
            ("", ""),
            ("abc", "abc"),
            ("abcd", "abc"),
            ("abcde", "abc"),
            ("aéz", "aé"),
            ("abé", "ab"),
        ] {
            let mut dst = [0; 4];
            copy_text(&mut dst, input);
            assert_eq!(text(&dst), expected);
            assert_eq!(dst.last(), Some(&0));
        }
        let mut empty = [];
        copy_text(&mut empty, "é");
        assert_eq!(empty, []);
        let mut single = [0];
        copy_text(&mut single, "abc");
        assert_eq!(single, [0]);
    }

    #[test]
    fn given_utf8_at_buffer_bound_when_copied_then_only_complete_characters_fit() {
        // These sizes exercise a split character and an exact fit before the nul.
        for (input, expected) in [("a\u{1f980}", "a"), ("€", "€"), ("€z", "€")] {
            let mut dst = [0; 4];
            copy_text(&mut dst, input);
            assert_eq!(text(&dst), expected);
            assert_eq!(dst.last(), Some(&0));
        }
    }

    macro_rules! both {
        ($f:ident, $f32:ident, $($core:ident)::+, ($($x:expr),+)) => {
            mod $f {
                use super::*;
                #[test]
                fn f64_bits() {
                    let mut out: f64 = 12345.0;
                    // SAFETY: `out` is valid for one write, as the callee requires.
                    let st = unsafe { $f($($x,)+ &mut out, core::ptr::null_mut()) };
                    assert_eq!(st, 0);
                    assert_eq!(out.to_bits(), $($core)::+::<f64>($($x),+).unwrap().to_bits());
                }
                #[test]
                fn f32_bits() {
                    let mut out: f32 = 12345.0;
                    // SAFETY: `out` is valid for one write, as the callee requires.
                    let st = unsafe { $f32($($x,)+ &mut out, core::ptr::null_mut()) };
                    assert_eq!(st, 0);
                    assert_eq!(out.to_bits(), $($core)::+::<f32>($($x),+).unwrap().to_bits());
                }
            }
        };
    }
    macro_rules! withdrawn {
        ($f:ident, $f32:ident, ($($x:expr),+)) => {
            mod $f {
                use super::*;
                #[test]
                fn f64_withdrawn() {
                    let mut out: f64 = 12345.0;
                    // SAFETY: `out` is valid for one write, as the callee requires.
                    let st = unsafe { $f($($x,)+ &mut out, core::ptr::null_mut()) };
                    assert_eq!(st, 2);
                    assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
                }
                #[test]
                fn f32_withdrawn() {
                    let mut out: f32 = 12345.0;
                    // SAFETY: `out` is valid for one write, as the callee requires.
                    let st = unsafe { $f32($($x,)+ &mut out, core::ptr::null_mut()) };
                    assert_eq!(st, 2);
                    assert_eq!(out.to_bits(), 12345.0_f32.to_bits());
                }
            }
        };
    }
    use core_crate as c;
    withdrawn!(
        rm_fluidfittings_cv_to_kv,
        rm_fluidfittings_cv_to_kv_f32,
        (10.0)
    );
    withdrawn!(
        rm_fluidfittings_kv_to_cv,
        rm_fluidfittings_kv_to_cv_f32,
        (8.0)
    );
    withdrawn!(
        rm_fluidfittings_k_to_kv,
        rm_fluidfittings_k_to_kv_f32,
        (0.5, 0.1)
    );
    withdrawn!(
        rm_fluidfittings_kv_to_k,
        rm_fluidfittings_kv_to_k_f32,
        (8.0, 0.1)
    );
    both!(
        rm_fluidfittings_k_to_cv,
        rm_fluidfittings_k_to_cv_f32,
        c::valve::k_to_cv,
        (0.5, 0.1)
    );
    both!(
        rm_fluidfittings_cv_to_k,
        rm_fluidfittings_cv_to_k_f32,
        c::valve::cv_to_k,
        (10.0, 0.1)
    );
    both!(
        rm_fluidfittings_change_k_basis,
        rm_fluidfittings_change_k_basis_f32,
        c::basis::change_k_basis,
        (0.5, 0.1, 0.05)
    );
    both!(
        rm_fluidfittings_pressure_drop,
        rm_fluidfittings_pressure_drop_f32,
        c::basis::pressure_drop,
        (0.5, 998.0, 2.0)
    );
    both!(
        rm_fluidfittings_k_from_pressure_drop,
        rm_fluidfittings_k_from_pressure_drop_f32,
        c::basis::k_from_pressure_drop,
        (1000.0, 998.0, 2.0)
    );
    both!(
        rm_fluidfittings_expansion_sudden,
        rm_fluidfittings_expansion_sudden_f32,
        c::expansion::expansion_sudden,
        (0.05, 0.1)
    );

    both!(
        rm_fluidfittings_entrance_rounded,
        rm_fluidfittings_entrance_rounded_f32,
        c::entrance::entrance_rounded,
        (0.1, 0.02)
    );
    both!(
        rm_fluidfittings_entrance_angled,
        rm_fluidfittings_entrance_angled_f32,
        c::entrance::entrance_angled,
        (30.0)
    );
    both!(
        rm_fluidfittings_entrance_beveled,
        rm_fluidfittings_entrance_beveled_f32,
        c::entrance::entrance_beveled,
        (0.1, 0.01, 30.0)
    );
    both!(
        rm_fluidfittings_entrance_distance,
        rm_fluidfittings_entrance_distance_f32,
        c::entrance::entrance_distance,
        (0.1, 0.001)
    );
    both!(
        rm_fluidfittings_contraction_sudden,
        rm_fluidfittings_contraction_sudden_f32,
        c::contraction::contraction_sudden,
        (0.1, 0.05)
    );
    both!(
        rm_fluidfittings_contraction_rounded,
        rm_fluidfittings_contraction_rounded_f32,
        c::contraction::contraction_rounded,
        (0.1, 0.05, 0.02)
    );
    both!(
        rm_fluidfittings_contraction_conical,
        rm_fluidfittings_contraction_conical_f32,
        c::contraction::contraction_conical,
        (0.1, 0.05, 30.0, 0.02)
    );
    both!(
        rm_fluidfittings_diffuser_conical,
        rm_fluidfittings_diffuser_conical_f32,
        c::diffuser::diffuser_conical,
        (0.05, 0.1, 30.0, 0.02)
    );
    both!(
        rm_fluidfittings_bend_rounded,
        rm_fluidfittings_bend_rounded_f32,
        c::bend::bend_rounded,
        (0.1, 0.02, 30.0, 0.02)
    );
    both!(
        rm_fluidfittings_bend_miter,
        rm_fluidfittings_bend_miter_f32,
        c::bend::bend_miter,
        (30.0)
    );
    both!(
        rm_fluidfittings_orifice_expansibility,
        rm_fluidfittings_orifice_expansibility_f32,
        c::orifice::orifice_expansibility,
        (0.1, 0.05, 2e5, 1.9e5, 1.4)
    );
    both!(
        rm_fluidfittings_orifice_pressure_loss,
        rm_fluidfittings_orifice_pressure_loss_f32,
        c::orifice::orifice_pressure_loss,
        (0.1, 0.05, 0.6, 1000.0)
    );
    both!(
        rm_fluidfittings_orifice_loss_coefficient,
        rm_fluidfittings_orifice_loss_coefficient_f32,
        c::orifice::orifice_loss_coefficient,
        (0.1, 0.05, 0.6)
    );
    withdrawn!(
        rm_fluidfittings_isa_1932_nozzle_coefficient,
        rm_fluidfittings_isa_1932_nozzle_coefficient_f32,
        (0.1, 0.05, 1e5)
    );
    withdrawn!(
        rm_fluidfittings_long_radius_nozzle_coefficient,
        rm_fluidfittings_long_radius_nozzle_coefficient_f32,
        (0.1, 0.05, 1e5)
    );
    withdrawn!(
        rm_fluidfittings_venturi_nozzle_coefficient,
        rm_fluidfittings_venturi_nozzle_coefficient_f32,
        (0.1, 0.05)
    );
    both!(
        rm_fluidfittings_nozzle_expansibility,
        rm_fluidfittings_nozzle_expansibility_f32,
        c::nozzle::nozzle_expansibility,
        (0.1, 0.05, 2e5, 1.9e5, 1.4)
    );

    /// Entrance, exit, taps and meter functions for one type: bits of the core value.
    macro_rules! coded_bits {
        ($t:ty, $sharp:ident, $exit:ident, $oc:ident, $mf:ident, $dpf:ident) => {{
            let nul = core::ptr::null_mut();
            let mut out: $t = 12345.0;
            // SAFETY: `out` is valid for one write; `detail` is null.
            assert_eq!(unsafe { $sharp(&raw mut out, nul) }, 0);
            assert_eq!(out.to_bits(), c::entrance::entrance_sharp::<$t>().to_bits());
            // SAFETY: as above.
            assert_eq!(unsafe { $exit(&raw mut out, nul) }, 0);
            assert_eq!(out.to_bits(), c::entrance::exit_normal::<$t>().to_bits());
            for k in 0..=2 {
                // SAFETY: as above.
                assert_eq!(unsafe { $oc(0.1, 0.05, 1e5, k, &raw mut out, nul) }, 0);
                let want =
                    c::orifice::orifice_coefficient::<$t>(0.1, 0.05, 1e5, taps_of(k).unwrap());
                assert_eq!(out.to_bits(), want.unwrap().to_bits());
            }
            for k in 0..=5 {
                // SAFETY: as above.
                let st = unsafe { $mf(k, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0, &raw mut out, nul) };
                if k >= 3 {
                    assert_eq!(st, 2);
                    // SAFETY: as above.
                    let st = unsafe { $dpf(k, 0.1, 0.05, 0.8, 998.0, 1e-3, 1.0, &raw mut out, nul) };
                    assert_eq!(st, 2);
                    continue;
                }
                assert_eq!(st, 0);
                #[rustfmt::skip]
                let want = c::flow::mass_flow::<$t>(meter_of(k).unwrap(), 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0);
                assert_eq!(out.to_bits(), want.unwrap().to_bits());
                // SAFETY: as above.
                let st = unsafe { $dpf(k, 0.1, 0.05, 0.8, 998.0, 1e-3, 1.0, &raw mut out, nul) };
                assert_eq!(st, 0);
                #[rustfmt::skip]
                let want = c::flow::differential_pressure::<$t>(meter_of(k).unwrap(), 0.1, 0.05, 0.8, 998.0, 1e-3, 1.0);
                assert_eq!(out.to_bits(), want.unwrap().to_bits());
            }
            out = 12345.0;
            // SAFETY: as above; `out` stays at its marker on an error.
            let st = unsafe { $oc(0.1, 0.05, 1e5, 3, &raw mut out, nul) };
            assert_eq!(st, 1025);
            // SAFETY: as above.
            let st = unsafe { $mf(-1, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0, &raw mut out, nul) };
            assert_eq!(st, 257);
            // SAFETY: as above.
            let st = unsafe { $mf(0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.5, &raw mut out, nul) };
            assert_eq!(st, 1793);
            assert_eq!(out.to_bits(), <$t>::from(12345_u16).to_bits());
        }};
    }

    #[test]
    fn coded_functions_f64() {
        coded_bits!(
            f64,
            rm_fluidfittings_entrance_sharp,
            rm_fluidfittings_exit_normal,
            rm_fluidfittings_orifice_coefficient,
            rm_fluidfittings_mass_flow,
            rm_fluidfittings_differential_pressure
        );
    }

    #[test]
    fn coded_functions_f32() {
        coded_bits!(
            f32,
            rm_fluidfittings_entrance_sharp_f32,
            rm_fluidfittings_exit_normal_f32,
            rm_fluidfittings_orifice_coefficient_f32,
            rm_fluidfittings_mass_flow_f32,
            rm_fluidfittings_differential_pressure_f32
        );
    }

    #[test]
    fn meter_codes() {
        let want = [
            Meter::Orifice(Taps::Corner),
            Meter::Orifice(Taps::Flange),
            Meter::Orifice(Taps::DAndHalfD),
            Meter::Isa1932Nozzle,
            Meter::LongRadiusNozzle,
            Meter::VenturiNozzle,
        ];
        for (k, w) in (0..).zip(want) {
            assert_eq!(meter_of(k), Ok(w));
        }
        assert!(meter_of(6).is_err());
        assert!(taps_of(-1).is_err());
    }

    #[test]
    fn contraction_error_code() {
        let mut out = 12345.0_f64;
        // SAFETY: `out` is valid for one write; `detail` is null.
        let st = unsafe {
            rm_fluidfittings_contraction_sudden(0.1, 0.2, &raw mut out, core::ptr::null_mut())
        };
        let e = c::contraction::contraction_sudden::<f64>(0.1, 0.2).unwrap_err();
        assert_eq!(st, error_code(&e, &["d1", "d2"]));
        assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
    }

    #[test]
    fn null_out_new() {
        let n = core::ptr::null_mut();
        // SAFETY: the out pointer is null on purpose; `detail` is null.
        assert_eq!(unsafe { rm_fluidfittings_entrance_sharp(n, n.cast()) }, 260);
        // SAFETY: as above.
        let st = unsafe {
            rm_fluidfittings_mass_flow(0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0, n, n.cast())
        };
        assert_eq!(st, 2052);
    }

    #[test]
    fn new_details() {
        let mut o = 12345.0_f64;
        let po = &raw mut o;
        let mut d = junk();
        // SAFETY: `po` and `d` are valid for one write.
        let c = unsafe { rm_fluidfittings_orifice_coefficient(0.1, 0.05, 1e5, 3, po, &raw mut d) };
        assert_eq!(c, 1025);
        check_one(
            &d,
            c,
            "taps",
            "must be 0 (corner), 1 (flange) or 2 (D and D/2)",
        );
        let mut d = junk();
        // SAFETY: as above.
        let c = unsafe {
            rm_fluidfittings_mass_flow(0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.5, po, &raw mut d)
        };
        assert_eq!(c, 1793);
        check_one(&d, c, "epsilon", "must not be greater than 1");
        let mut d = junk();
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_contraction_sudden(0.1, 0.2, po, &raw mut d) };
        assert_eq!(c, 513);
        check_one(&d, c, "d2", "must not be larger than the other diameter");
        let mut d = junk();
        // SAFETY: as above; `out` is null on purpose.
        let c = unsafe { rm_fluidfittings_entrance_sharp(core::ptr::null_mut(), &raw mut d) };
        assert_eq!(c, 260);
        check_one(&d, c, "out", "the pointer is null");
    }

    #[test]
    fn error_inputs() {
        let mut out: f64 = 12345.0;
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_k_to_cv(-1.0, 0.1, &raw mut out, core::ptr::null_mut()) },
            257
        );
        assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_k_to_cv(0.5, f64::NAN, &raw mut out, core::ptr::null_mut()) },
            513
        );
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe {
                rm_fluidfittings_pressure_drop(
                    0.5,
                    998.0,
                    f64::NAN,
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            769
        );
        assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
    }

    #[test]
    fn null_out() {
        let n = core::ptr::null_mut();
        let n2 = core::ptr::null_mut();
        // SAFETY: the pointers are null or valid for one write, as the callee requires.
        assert_eq!(unsafe { rm_fluidfittings_cv_to_kv(10.0, n, n2) }, 516);
        // SAFETY: the pointers are null or valid for one write, as the callee requires.
        assert_eq!(unsafe { rm_fluidfittings_k_to_cv(0.5, 0.1, n, n2) }, 772);
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_pressure_drop(0.5, 998.0, 2.0, n, n2) },
            1028
        );
    }

    #[test]
    fn codes() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &[]), 2);
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "q",
                    reason: "r"
                },
                &["x"]
            ),
            1
        );
    }

    #[test]
    fn kinds_and_version() {
        assert_eq!(rm_fluidfittings_error_kind(769), 1);
        let name = |c: i32| {
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { CStr::from_ptr(rm_fluidfittings_error_kind_name(c)) }
                .to_str()
                .unwrap()
        };
        let want = [
            "ok",
            "invalid_input",
            "no_value",
            "no_convergence",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (i, w) in want.iter().enumerate() {
            assert_eq!(name(i32::try_from(i).unwrap()), *w);
        }
        assert_eq!(name(769), "invalid_input");
        assert_eq!(name(99), "unknown");
        // SAFETY: the pointers are null or valid for one write, as the callee requires.
        let v = unsafe { CStr::from_ptr(rm_fluidfittings_version()) };
        assert_eq!(v.to_str().unwrap(), core_crate::VERSION);
    }

    type D = RmFluidfittingsErrorDetail;
    const WITHDRAWN: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

    fn junk() -> D {
        let mut d = ZERO_DETAIL;
        d.code = 99;
        d.set = 31;
        d.expected = 7;
        d.field = [0x41; 32];
        d.reason = [0x42; 128];
        d
    }

    fn text(a: &[c_char]) -> &str {
        // SAFETY: `a` is a slice of `c_char`; `u8` has the same size and layout.
        let b = unsafe { core::slice::from_raw_parts(a.as_ptr().cast::<u8>(), a.len()) };
        let n = b.iter().position(|x| *x == 0).expect("zero at the end");
        assert!(b.iter().skip(n).all(|x| *x == 0));
        core::str::from_utf8(b.get(..n).unwrap()).unwrap()
    }

    #[test]
    fn layout() {
        assert_eq!(size_of::<D>(), 208);
        assert_eq!(core::mem::offset_of!(D, code), 0);
        assert_eq!(core::mem::offset_of!(D, set), 4);
        assert_eq!(core::mem::offset_of!(D, expected), 8);
        assert_eq!(core::mem::offset_of!(D, found), 16);
        assert_eq!(core::mem::offset_of!(D, index), 24);
        assert_eq!(core::mem::offset_of!(D, expected_value), 32);
        assert_eq!(core::mem::offset_of!(D, found_value), 40);
        assert_eq!(core::mem::offset_of!(D, field), 48);
        assert_eq!(core::mem::offset_of!(D, reason), 80);
    }

    /// The four error calls of the spec, for one type, with a detail pointer.
    macro_rules! four {
        ($t:ty, $max:expr, $d:expr, $cv_to_k:ident, $kv_to_cv:ident, $k_to_cv:ident, $pd:ident) => {{
            let d: *mut D = $d;
            let mut out: $t = 12345.0;
            let o = &raw mut out;
            // SAFETY: `o` and `d` are valid for one write or null, as the callee requires.
            let r0 = unsafe { $k_to_cv(-1.0, 0.1, o, d) };
            // SAFETY: as above.
            let r1 = unsafe { $pd(0.5, 998.0, <$t>::NAN, o, d) };
            // SAFETY: as above.
            let r2 = unsafe { $kv_to_cv($max, o, d) };
            // SAFETY: `d` is valid or null; `out` is null on purpose.
            let r3 = unsafe { $cv_to_k(10.0, 0.1, core::ptr::null_mut(), d) };
            let r = [r0, r1, r2, r3];
            assert_eq!(out.to_bits(), <$t>::from(12345_u16).to_bits());
            r
        }};
    }

    fn check_one(d: &D, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(text(&d.field), field);
        assert_eq!(text(&d.reason), reason);
    }

    #[test]
    fn details_and_null_detail() {
        let want = [257, 769, 2, 772];
        let mut dd = junk();
        let a = four!(
            f64,
            f64::MAX,
            &raw mut dd,
            rm_fluidfittings_cv_to_k,
            rm_fluidfittings_kv_to_cv,
            rm_fluidfittings_k_to_cv,
            rm_fluidfittings_pressure_drop
        );
        let b = four!(
            f64,
            f64::MAX,
            core::ptr::null_mut(),
            rm_fluidfittings_cv_to_k,
            rm_fluidfittings_kv_to_cv,
            rm_fluidfittings_k_to_cv,
            rm_fluidfittings_pressure_drop
        );
        assert_eq!((a, b), (want, want));
        check_one(&dd, 772, "out", "the pointer is null");
        let mut df = junk();
        let a = four!(
            f32,
            f32::MAX,
            &raw mut df,
            rm_fluidfittings_cv_to_k_f32,
            rm_fluidfittings_kv_to_cv_f32,
            rm_fluidfittings_k_to_cv_f32,
            rm_fluidfittings_pressure_drop_f32
        );
        let b = four!(
            f32,
            f32::MAX,
            core::ptr::null_mut(),
            rm_fluidfittings_cv_to_k_f32,
            rm_fluidfittings_kv_to_cv_f32,
            rm_fluidfittings_k_to_cv_f32,
            rm_fluidfittings_pressure_drop_f32
        );
        assert_eq!((a, b), (want, want));
        check_one(&df, 772, "out", "the pointer is null");
    }

    #[test]
    fn each_call_fills_its_struct() {
        let mut o = 12345.0_f64;
        let mut d = junk();
        // SAFETY: `o` and `d` are valid for one write, as the callee requires.
        let c = unsafe { rm_fluidfittings_k_to_cv(-1.0, 0.1, &raw mut o, &raw mut d) };
        check_one(&d, c, "k", "must be finite and greater than 0");
        let mut d = junk();
        // SAFETY: as above.
        let c =
            unsafe { rm_fluidfittings_pressure_drop(0.5, 998.0, f64::NAN, &raw mut o, &raw mut d) };
        check_one(&d, c, "v", "must be finite");
        let mut d = junk();
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_kv_to_cv(f64::MAX, &raw mut o, &raw mut d) };
        check_one(&d, c, "", WITHDRAWN);
        let mut d = junk();
        let mut o32 = 12345.0_f32;
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_kv_to_cv_f32(f32::MAX, &raw mut o32, &raw mut d) };
        check_one(&d, c, "", WITHDRAWN);
        let mut d = junk();
        // SAFETY: `d` is valid; `out` is null on purpose.
        let c = unsafe { rm_fluidfittings_cv_to_k(10.0, 0.1, core::ptr::null_mut(), &raw mut d) };
        check_one(&d, c, "out", "the pointer is null");
        assert_eq!(o.to_bits(), 12345.0_f64.to_bits());
    }

    #[test]
    fn success_zeroes() {
        let mut d = junk();
        let mut o = 0.0_f64;
        // SAFETY: `o` and `d` are valid for one write.
        let c = unsafe { rm_fluidfittings_k_to_cv(0.5, 0.1, &raw mut o, &raw mut d) };
        assert_eq!(c, 0);
        assert_eq!(d, ZERO_DETAIL);
        let mut d = junk();
        let mut o = 0.0_f32;
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_k_to_cv_f32(0.5, 0.1, &raw mut o, &raw mut d) };
        assert_eq!(c, 0);
        assert_eq!(d, ZERO_DETAIL);
    }

    #[test]
    fn fault_of_variants() {
        let e = Error::InvalidInput {
            name: "d",
            reason: "r",
        };
        for (names, code) in [(&["k", "d"][..], 513), (&["x"][..], 1)] {
            let f = fault_of(&e, names);
            let d = f.detail();
            check_one(&d, code, "d", "r");
            assert_eq!((d.expected_value, d.found_value), (0.0, 0.0));
        }
        let d = fault_of(&Error::NoValue { reason: "r" }, &[]).detail();
        check_one(&d, 2, "", "r");
        let d = fault_of(&Error::NoConvergence { reason: "r" }, &[]).detail();
        check_one(&d, 3, "", "r");
    }

    #[test]
    fn text_copy() {
        let ascii = "abcdefghijklmnopqrstuvwxyzabcdefghijklmn";
        for (len, want) in [(31, 31), (32, 31), (40, 31)] {
            let mut a = [1; 32];
            copy_text(&mut a, ascii.get(..len).unwrap());
            // bytes after the text must be zero: the buffer was not zero, so clear first
            assert_eq!(a.get(31).copied(), Some(1));
            let mut z = [0; 32];
            copy_text(&mut z, ascii.get(..len).unwrap());
            assert_eq!(text(&z).len(), want);
        }
        let s = "a".repeat(30) + "\u{e9}";
        let mut z = [0; 32];
        copy_text(&mut z, &s);
        assert_eq!(text(&z).len(), 30);
        let s = "a".repeat(29) + "\u{e9}b";
        let mut z = [0; 32];
        copy_text(&mut z, &s);
        assert_eq!(text(&z).len(), 31);
        let long = "x".repeat(200);
        let mut r = [0; 128];
        copy_text(&mut r, &long);
        assert_eq!(text(&r).len(), 127);
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_fills() {
        let r = call::<f64>(|| panic!("test panic"));
        assert!(r.is_err());
        let mut d = junk();
        let f = Fault {
            code: RM_FLUIDFITTINGS_PANIC,
            field: "",
            reason: "the library had an internal error",
        };
        assert_eq!(finish(Err(f), &raw mut d), 5);
        check_one(&d, 5, "", "the library had an internal error");
    }

    #[test]
    fn threads() {
        std::thread::scope(|s| {
            for i in 0..4_usize {
                s.spawn(move || {
                    for _ in 0..50 {
                        let mut d = junk();
                        let mut o = 1.0_f64;
                        let po = &raw mut o;
                        let pd = &raw mut d;
                        let c = match i {
                            // SAFETY: `po` and `pd` are valid and private to this thread.
                            0 => unsafe { rm_fluidfittings_k_to_cv(-1.0, 0.1, po, pd) },
                            // SAFETY: as above.
                            1 => unsafe {
                                rm_fluidfittings_pressure_drop(0.5, 998.0, f64::NAN, po, pd)
                            },
                            // SAFETY: as above.
                            2 => unsafe { rm_fluidfittings_kv_to_cv(f64::MAX, po, pd) },
                            // SAFETY: as above; `out` is null on purpose.
                            _ => unsafe {
                                rm_fluidfittings_cv_to_k(10.0, 0.1, core::ptr::null_mut(), pd)
                            },
                        };
                        let f = ["k", "v", "", "out"];
                        assert_eq!(c, d.code);
                        assert_eq!(text(&d.field), *f.get(i).unwrap());
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod mutants_13_call {
    use super::{call, copy_text};
    use ricemath_fluid_fittings::Error;

    #[test]
    fn given_short_zeroed_buffers_when_text_is_copied_then_utf8_and_nul_fit() {
        // Given zeroed destination storage, when text reaches or exceeds its
        // capacity, then only complete UTF-8 characters precede the final nul.
        let mut empty = [];
        copy_text(&mut empty, "abc");
        let mut one = [0; 1];
        copy_text(&mut one, "abc");
        assert_eq!(one, [0]);
        let mut exact = [0; 4];
        copy_text(&mut exact, "abc");
        assert_eq!(exact.map(|c| c.to_ne_bytes()[0]), *b"abc\0");
        let mut short = [0; 4];
        copy_text(&mut short, "abcde");
        assert_eq!(short.map(|c| c.to_ne_bytes()[0]), *b"abc\0");
        let mut unicode = [0; 3];
        copy_text(&mut unicode, "aé");
        assert_eq!(unicode.map(|c| c.to_ne_bytes()[0]), *b"a\0\0");
    }

    #[test]
    fn given_closure_when_called_then_it_runs_once_and_preserves_its_result() {
        // Given a closure with an observable effect, when call runs in either
        // feature mode, then it executes once and forwards the nested result.
        let mut calls = 0;
        let result = call(|| {
            calls += 1;
            Ok(7_u32)
        });
        assert_eq!(calls, 1);
        assert_eq!(result, Ok(Ok(7)));

        let error = Error::InvalidInput {
            name: "cv",
            reason: "test error",
        };
        let result = call::<u32>(|| {
            calls += 1;
            Err(error)
        });
        assert_eq!(calls, 2);
        assert_eq!(result, Ok(Err(error)));
    }
}

#[cfg(test)]
mod mutants_14_call {
    use super::{Error, call, copy_text};
    use core::{cell::Cell, ffi::c_char};

    #[test]
    fn given_closure_when_called_then_runs_once_and_forwards_nondefault_value() {
        // Given a non-Default result, when call runs, then it executes the
        // closure exactly once and forwards its result without a Default bound.
        struct Value(u32);
        let count = Cell::new(0);
        let result = call(|| {
            count.set(count.get() + 1);
            Ok(Value(17))
        });
        assert_eq!(count.get(), 1);
        assert_eq!(result.unwrap().ok().unwrap().0, 17);

        // Given a core error, when call runs, then it preserves that error.
        let error = Error::InvalidInput {
            name: "d1",
            reason: "test error",
        };
        assert_eq!(call::<Value>(|| Err(error)).unwrap().err(), Some(error));
    }

    #[test]
    fn given_short_buffers_when_text_copied_then_utf8_and_final_nul_survive() {
        // Given zeroed detail buffers, when text is truncated, then copying
        // retains whole UTF-8 characters and reserves the last byte for nul.
        for (length, expected) in [(0, ""), (1, ""), (2, ""), (3, "é"), (4, "éx")] {
            let mut storage = [0; 4];
            let dst: &mut [c_char] = storage.get_mut(..length).unwrap();
            copy_text(dst, "éx");
            let bytes = storage.map(|c| c.to_ne_bytes()[0]);
            let bytes = bytes.get(..length).unwrap();
            assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
            assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
            if length > 0 {
                assert_eq!(bytes.last(), Some(&0));
            }
        }
    }
}

#[cfg(test)]
mod mutants_15_call {
    use super::{Error, call};
    use core::cell::Cell;

    #[test]
    fn given_effectful_closure_when_called_then_result_and_effect_are_preserved() {
        // Given an observable closure, when call runs with either feature mode,
        // then it invokes the closure once and preserves a non-default result.
        let calls = Cell::new(0);
        let result = call(|| {
            calls.set(calls.get() + 1);
            Ok(23_u32)
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(result, Ok(Ok(23)));

        // Given an error closure, when call runs, then the error also survives.
        let error = Error::InvalidInput {
            name: "cv",
            reason: "test error",
        };
        let result = call::<u32>(|| {
            calls.set(calls.get() + 1);
            Err(error)
        });
        assert_eq!(calls.get(), 2);
        assert_eq!(result, Ok(Err(error)));
    }
}

#[cfg(all(test, feature = "std"))]
mod mutants_22_call {
    use super::copy_text;
    use core::time::Duration;
    use std::{sync::mpsc, thread};

    #[test]
    fn given_text_when_copied_then_the_copy_loop_ends() {
        // Given empty, ASCII and multi-byte text, when copy_text runs, then it returns.
        // A loop with no end would hang the other tests too, so end the whole process.
        let (done, wait) = mpsc::channel();
        thread::spawn(move || {
            for text in ["", "abc", "éx"] {
                copy_text(&mut [0; 3], text);
            }
            done.send(())
        });
        if wait.recv_timeout(Duration::from_secs(4)).is_err() {
            std::process::abort();
        }
    }
}
