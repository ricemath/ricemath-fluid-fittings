//! The optional measured `_u` and `_f32_u` exports of the C library.
//!
//! Each export takes one `rm_measured` struct for each real input of the plain call (the other
//! arguments keep their place) and writes one `rm_measured_out` through `out`. The body is the
//! shared propagation of the `_propagate` exports with the identity correlation. `*out` is
//! written once, and only when the whole call succeeds.

use super::propagate::{fault_of_uncertain, position};
use super::{
    Fault, RM_FLUIDFITTINGS_NULL_POINTER, RmFluidfittingsErrorDetail, finish, with_position,
};
use ricemath_fluid_fittings::Float;
use ricemath_fluid_fittings::uncertain::{Propagated, UncertainError};

/// A number with an uncertainty: the C struct `rm_measured` (or `rm_measured_f32`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Measured<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured result: the C struct `rm_measured_out` (or `rm_measured_out_f32`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeasuredOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0, or kind + 256 * (k + 1).
    pub note: i32,
}

/// Shared body of the measured exports with one output and `N` inputs.
///
/// # Safety
/// `out` and `detail` are each null or aligned and writable for one value.
unsafe fn measured_one<T: Float, const N: usize>(
    names: [&str; N],
    x: [T; N],
    u: [T; N],
    out: *mut MeasuredOut<T>,
    detail: *mut RmFluidfittingsErrorDetail,
    f: impl FnOnce([T; N], [T; N]) -> Result<Propagated<T, N>, UncertainError>,
) -> i32 {
    if out.is_null() {
        let fault = Fault {
            code: with_position(RM_FLUIDFITTINGS_NULL_POINTER, Some(N)),
            field: "out",
            reason: "the pointer is null",
        };
        return finish(Err(fault), detail);
    }
    match f(x, u) {
        Err(e) => finish(Err(fault_of_uncertain(&e, &names)), detail),
        Ok(p) => {
            let note = p
                .output
                .warning
                .map_or(0, |w| with_position(1, position(w.input, &names)));
            let result = MeasuredOut {
                value: p.output.value,
                std_dev: p.output.std_dev,
                note,
            };
            // SAFETY: `out` is not null and the caller promises it is aligned and writable.
            unsafe { out.write(result) };
            finish(Ok(()), detail)
        }
    }
}

/// Declares the `_u` and `_f32_u` exports of one function.
macro_rules! measured_pair {
    ($f64n:ident, $f32n:ident, $path:expr, $n:literal, [$($a:ident),*]) => {
        /// Measured call in double precision.
        ///
        /// # Safety
        /// `out` and `detail` are each null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64n(
            $($a: Measured<f64>,)*
            out: *mut MeasuredOut<f64>,
            detail: *mut RmFluidfittingsErrorDetail,
        ) -> i32 {
            // SAFETY: the contract of this function is the contract of `measured_one`.
            unsafe {
                measured_one::<f64, $n>(
                    [$(stringify!($a)),*],
                    [$($a.value),*],
                    [$($a.std_dev),*],
                    out,
                    detail,
                    |x, u| $path(x, u, None),
                )
            }
        }
        /// Measured call in single precision.
        ///
        /// # Safety
        /// `out` and `detail` are each null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32n(
            $($a: Measured<f32>,)*
            out: *mut MeasuredOut<f32>,
            detail: *mut RmFluidfittingsErrorDetail,
        ) -> i32 {
            // SAFETY: the contract of this function is the contract of `measured_one`.
            unsafe {
                measured_one::<f32, $n>(
                    [$(stringify!($a)),*],
                    [$($a.value),*],
                    [$($a.std_dev),*],
                    out,
                    detail,
                    |x, u| $path(x, u, None),
                )
            }
        }
    };
}

/// Declares the exports of a list of functions with no code argument.
macro_rules! measured_list {
    ($($m:ident :: $f:ident, $e64:ident, $e32:ident, $n:literal, [$($a:ident),*];)*) => {
        $(measured_pair!($e64, $e32, ricemath_fluid_fittings::$m::$f, $n, [$($a),*]);)*
    };
}

measured_list! {
    valve::cv_to_kv_propagate, rm_fluid_fittings_cv_to_kv_u, rm_fluid_fittings_cv_to_kv_f32_u, 1, [cv];
    valve::kv_to_cv_propagate, rm_fluid_fittings_kv_to_cv_u, rm_fluid_fittings_kv_to_cv_f32_u, 1, [kv];
    valve::k_to_kv_propagate, rm_fluid_fittings_k_to_kv_u, rm_fluid_fittings_k_to_kv_f32_u, 2, [k, d];
    valve::kv_to_k_propagate, rm_fluid_fittings_kv_to_k_u, rm_fluid_fittings_kv_to_k_f32_u, 2, [kv, d];
    valve::k_to_cv_propagate, rm_fluid_fittings_k_to_cv_u, rm_fluid_fittings_k_to_cv_f32_u, 2, [k, d];
    valve::cv_to_k_propagate, rm_fluid_fittings_cv_to_k_u, rm_fluid_fittings_cv_to_k_f32_u, 2, [cv, d];
    basis::change_k_basis_propagate, rm_fluid_fittings_change_k_basis_u, rm_fluid_fittings_change_k_basis_f32_u, 3, [k1, d1, d2];
    basis::pressure_drop_propagate, rm_fluid_fittings_pressure_drop_u, rm_fluid_fittings_pressure_drop_f32_u, 3, [k, rho, v];
    basis::k_from_pressure_drop_propagate, rm_fluid_fittings_k_from_pressure_drop_u, rm_fluid_fittings_k_from_pressure_drop_f32_u, 3, [dp, rho, v];
    expansion::expansion_sudden_propagate, rm_fluid_fittings_expansion_sudden_u, rm_fluid_fittings_expansion_sudden_f32_u, 2, [d1, d2];
    entrance::entrance_rounded_propagate, rm_fluid_fittings_entrance_rounded_u, rm_fluid_fittings_entrance_rounded_f32_u, 2, [d, rc];
    entrance::entrance_angled_propagate, rm_fluid_fittings_entrance_angled_u, rm_fluid_fittings_entrance_angled_f32_u, 1, [angle];
    entrance::entrance_beveled_propagate, rm_fluid_fittings_entrance_beveled_u, rm_fluid_fittings_entrance_beveled_f32_u, 3, [d, l, angle];
    entrance::entrance_beveled_orifice_propagate, rm_fluid_fittings_entrance_beveled_orifice_u, rm_fluid_fittings_entrance_beveled_orifice_f32_u, 4, [d, d_o, l, angle];
    entrance::entrance_distance_propagate, rm_fluid_fittings_entrance_distance_u, rm_fluid_fittings_entrance_distance_f32_u, 2, [d, t];
    contraction::contraction_sudden_propagate, rm_fluid_fittings_contraction_sudden_u, rm_fluid_fittings_contraction_sudden_f32_u, 2, [d1, d2];
    contraction::contraction_rounded_propagate, rm_fluid_fittings_contraction_rounded_u, rm_fluid_fittings_contraction_rounded_f32_u, 3, [d1, d2, rc];
    contraction::contraction_conical_propagate, rm_fluid_fittings_contraction_conical_u, rm_fluid_fittings_contraction_conical_f32_u, 4, [d1, d2, angle, fd];
    contraction::contraction_beveled_propagate, rm_fluid_fittings_contraction_beveled_u, rm_fluid_fittings_contraction_beveled_f32_u, 4, [d1, d2, l, angle];
    bend::bend_rounded_propagate, rm_fluid_fittings_bend_rounded_u, rm_fluid_fittings_bend_rounded_f32_u, 4, [d, rc, angle, fd];
    bend::bend_miter_propagate, rm_fluid_fittings_bend_miter_u, rm_fluid_fittings_bend_miter_f32_u, 1, [angle];
    diffuser::diffuser_conical_propagate, rm_fluid_fittings_diffuser_conical_u, rm_fluid_fittings_diffuser_conical_f32_u, 4, [d1, d2, angle, fd];
    diffuser::diffuser_curved_propagate, rm_fluid_fittings_diffuser_curved_u, rm_fluid_fittings_diffuser_curved_f32_u, 3, [d1, d2, l];
    diffuser::diffuser_pipe_reducer_propagate, rm_fluid_fittings_diffuser_pipe_reducer_u, rm_fluid_fittings_diffuser_pipe_reducer_f32_u, 5, [d1, d2, l, fd1, fd2];
    nozzle::isa_1932_nozzle_coefficient_propagate, rm_fluid_fittings_isa_1932_nozzle_coefficient_u, rm_fluid_fittings_isa_1932_nozzle_coefficient_f32_u, 3, [d, d_o, re_d];
    nozzle::long_radius_nozzle_coefficient_propagate, rm_fluid_fittings_long_radius_nozzle_coefficient_u, rm_fluid_fittings_long_radius_nozzle_coefficient_f32_u, 3, [d, d_o, re_d];
    nozzle::venturi_nozzle_coefficient_propagate, rm_fluid_fittings_venturi_nozzle_coefficient_u, rm_fluid_fittings_venturi_nozzle_coefficient_f32_u, 2, [d, d_o];
    nozzle::nozzle_expansibility_propagate, rm_fluid_fittings_nozzle_expansibility_u, rm_fluid_fittings_nozzle_expansibility_f32_u, 5, [d, d_o, p1, p2, kappa];
    orifice::orifice_expansibility_propagate, rm_fluid_fittings_orifice_expansibility_u, rm_fluid_fittings_orifice_expansibility_f32_u, 5, [d, d_o, p1, p2, kappa];
    orifice::orifice_pressure_loss_propagate, rm_fluid_fittings_orifice_pressure_loss_u, rm_fluid_fittings_orifice_pressure_loss_f32_u, 4, [d, d_o, c, dp];
    orifice::orifice_loss_coefficient_propagate, rm_fluid_fittings_orifice_loss_coefficient_u, rm_fluid_fittings_orifice_loss_coefficient_f32_u, 3, [d, d_o, c];
    orifice::orifice_quarter_circle_coefficient_propagate, rm_fluid_fittings_orifice_quarter_circle_coefficient_u, rm_fluid_fittings_orifice_quarter_circle_coefficient_f32_u, 2, [d, d_o];
    orifice::orifice_coefficient_from_loss_propagate, rm_fluid_fittings_orifice_coefficient_from_loss_u, rm_fluid_fittings_orifice_coefficient_from_loss_f32_u, 3, [d, d_o, k];
}
