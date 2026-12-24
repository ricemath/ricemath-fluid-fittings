//! The optional `_propagate` exports of the C library: correlated propagation of the
//! uncertainty of the inputs through one function, with an optional gradient.
//!
//! Each export flattens the real inputs in the order of the plain call. Nothing is written to an
//! output buffer unless the whole call succeeds.

use super::{
    Fault, RM_FLUIDFITTINGS_INVALID_INPUT, RM_FLUIDFITTINGS_NO_VALUE,
    RM_FLUIDFITTINGS_NULL_POINTER, RM_FLUIDFITTINGS_UNKNOWN_ERROR, RmFluidfittingsErrorDetail,
    fault_of, finish, meter_of, taps_of, with_position,
};
use ricemath_fluid_fittings::uncertain::{Propagated, UncertainError};

/// The 0-based position of an input name.
pub(super) fn position(input: &str, names: &[&str]) -> Option<usize> {
    names.iter().position(|n| *n == input)
}

pub(super) fn fault_of_uncertain(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: with_position(RM_FLUIDFITTINGS_INVALID_INPUT, position(input, names)),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_FLUIDFITTINGS_INVALID_INPUT,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_FLUIDFITTINGS_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault {
            code: RM_FLUIDFITTINGS_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

/// The four output pointers of a propagation with one output.
struct Outs {
    value: *mut f64,
    std_dev: *mut f64,
    note: *mut i32,
    grad: *mut f64,
}

/// Shared body of the `_propagate` exports with one output and `N` inputs.
///
/// # Safety
/// `value` and `std_dev` are null or readable for `N` values; `corr` is null or readable for
/// `N * N` values; each pointer of `outs` is null or writable (`grad`: for `N` values); `detail`
/// is null or writable for one struct.
unsafe fn propagate_one<const N: usize>(
    value: *const f64,
    std_dev: *const f64,
    corr: *const f64,
    outs: &Outs,
    detail: *mut RmFluidfittingsErrorDetail,
    names: [&str; N],
    f: impl FnOnce(
        [f64; N],
        [f64; N],
        Option<&[[f64; N]; N]>,
    ) -> Result<Propagated<f64, N>, UncertainError>,
) -> i32 {
    let missing = [
        (value.is_null(), "value"),
        (std_dev.is_null(), "std_dev"),
        (outs.value.is_null(), "out_value"),
        (outs.std_dev.is_null(), "out_std_dev"),
        (outs.note.is_null(), "out_note"),
    ]
    .into_iter()
    .find(|(null, _)| *null);
    if let Some((_, field)) = missing {
        let fault = Fault {
            code: with_position(RM_FLUIDFITTINGS_NULL_POINTER, Some(N)),
            field,
            reason: "the pointer is null",
        };
        return finish(Err(fault), detail);
    }
    // SAFETY: the caller promises `value` holds `N` values; it is not null.
    let xs = unsafe { core::slice::from_raw_parts(value, N) };
    // SAFETY: the caller promises `std_dev` holds `N` values; it is not null.
    let us = unsafe { core::slice::from_raw_parts(std_dev, N) };
    let mut x = [0.0_f64; N];
    let mut u = [0.0_f64; N];
    for ((dst, a), (dst_u, b)) in x.iter_mut().zip(xs).zip(u.iter_mut().zip(us)) {
        *dst = *a;
        *dst_u = *b;
    }
    let mut r = [[0.0_f64; N]; N];
    if !corr.is_null() {
        // SAFETY: the caller promises `corr` holds `N * N` values.
        let flat = unsafe { core::slice::from_raw_parts(corr, N * N) };
        for (row, src) in r.iter_mut().zip(flat.chunks(N)) {
            for (dst, a) in row.iter_mut().zip(src) {
                *dst = *a;
            }
        }
    }
    let result = f(x, u, if corr.is_null() { None } else { Some(&r) });
    match result {
        Err(e) => finish(Err(fault_of_uncertain(&e, &names)), detail),
        Ok(p) => {
            let note = p
                .output
                .warning
                .map_or(0, |w| with_position(1, position(w.input, &names)));
            // SAFETY: the three outputs are not null and writable.
            unsafe { put(outs.value, p.output.value) };
            // SAFETY: as above.
            unsafe { put(outs.std_dev, p.output.std_dev) };
            // SAFETY: as above.
            unsafe { put(outs.note, note) };
            if !outs.grad.is_null() {
                // SAFETY: `grad` is not null and the caller promises `N` writable values.
                let dst = unsafe { core::slice::from_raw_parts_mut(outs.grad, N) };
                for (d, g) in dst.iter_mut().zip(p.gradient.iter()) {
                    *d = *g;
                }
            }
            finish(Ok(()), detail)
        }
    }
}

/// Writes one value.
///
/// # Safety
/// `p` is not null, aligned and writable.
unsafe fn put<T>(p: *mut T, v: T) {
    // SAFETY: the contract of this function.
    unsafe { p.write(v) };
}

macro_rules! propagate_export {
    ($doc:expr, $name:ident, $n:literal, $path:path, [$($a:literal),*]) => {
        #[doc = $doc]
        ///
        /// `value` and `std_dev` hold the inputs in the order of the plain call; `corr` is
        /// row-major n by n, or null for the identity; `out_grad` is null or the gradient.
        ///
        /// # Safety
        /// `value` and `std_dev` are readable for n values, `corr` is null or readable for n * n
        /// values, each out pointer is null or writable (`out_grad`: n values), `detail` is null
        /// or writable for one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const f64,
            std_dev: *const f64,
            corr: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmFluidfittingsErrorDetail,
        ) -> i32 {
            let outs = Outs { value: out_value, std_dev: out_std_dev, note: out_note, grad: out_grad };
            // SAFETY: the contract of this function is the contract of `propagate_one`.
            unsafe { propagate_one::<$n>(value, std_dev, corr, &outs, detail, [$($a),*], $path) }
        }
    };
}

propagate_export!(
    "Propagated K on a new diameter basis.",
    rm_fluidfittings_change_k_basis_propagate,
    3,
    ricemath_fluid_fittings::basis::change_k_basis_propagate::<f64>,
    ["k1", "d1", "d2"]
);
propagate_export!(
    "Propagated pressure drop.",
    rm_fluidfittings_pressure_drop_propagate,
    3,
    ricemath_fluid_fittings::basis::pressure_drop_propagate::<f64>,
    ["k", "rho", "v"]
);
propagate_export!(
    "Propagated K from pressure drop.",
    rm_fluidfittings_k_from_pressure_drop_propagate,
    3,
    ricemath_fluid_fittings::basis::k_from_pressure_drop_propagate::<f64>,
    ["dp", "rho", "v"]
);

/// Exports with one more code, the taps (after `std_dev`, as in the Rust call).
macro_rules! propagate_export_taps {
    ($doc:literal, $name:ident, $n:literal, $path:path, [$($a:literal),*]) => {
        #[doc = $doc]
        ///
        /// `taps` is 0 (corner), 1 (flange) or 2 (D and D/2); the other arguments are as for the
        /// other `_propagate` exports.
        ///
        /// # Safety
        /// As for the other `_propagate` exports.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const f64,
            std_dev: *const f64,
            taps: i32,
            corr: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmFluidfittingsErrorDetail,
        ) -> i32 {
            let outs = Outs { value: out_value, std_dev: out_std_dev, note: out_note, grad: out_grad };
            let f = |x: [f64; $n], u: [f64; $n], r: Option<&[[f64; $n]; $n]>| {
                let t = taps_of(taps).map_err(UncertainError::Plain)?;
                $path(x, u, t, r)
            };
            // SAFETY: the contract of this function is the contract of `propagate_one`.
            unsafe { propagate_one::<$n>(value, std_dev, corr, &outs, detail, [$($a),*], f) }
        }
    };
}

/// Exports with a meter code first, as in the plain call.
macro_rules! propagate_export_meter {
    ($doc:literal, $name:ident, $n:literal, $path:path, [$($a:literal),*]) => {
        #[doc = $doc]
        ///
        /// `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`); the other arguments are as for the
        /// other `_propagate` exports.
        ///
        /// # Safety
        /// As for the other `_propagate` exports.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            meter: i32,
            value: *const f64,
            std_dev: *const f64,
            corr: *const f64,
            out_value: *mut f64,
            out_std_dev: *mut f64,
            out_note: *mut i32,
            out_grad: *mut f64,
            detail: *mut RmFluidfittingsErrorDetail,
        ) -> i32 {
            let outs = Outs { value: out_value, std_dev: out_std_dev, note: out_note, grad: out_grad };
            let f = |x: [f64; $n], u: [f64; $n], r: Option<&[[f64; $n]; $n]>| {
                let m = meter_of(meter).map_err(UncertainError::Plain)?;
                $path(m, x, u, r)
            };
            // SAFETY: the contract of this function is the contract of `propagate_one`.
            unsafe { propagate_one::<$n>(value, std_dev, corr, &outs, detail, [$($a),*], f) }
        }
    };
}

propagate_export_taps!(
    "Propagated orifice discharge coefficient.",
    rm_fluidfittings_orifice_coefficient_propagate,
    3,
    ricemath_fluid_fittings::orifice::orifice_coefficient_propagate::<f64>,
    ["d", "d_o", "re_d"]
);
propagate_export_meter!(
    "Propagated mass flow.",
    rm_fluidfittings_mass_flow_propagate,
    6,
    ricemath_fluid_fittings::flow::mass_flow_propagate::<f64>,
    ["d", "d_o", "dp", "rho", "mu", "epsilon"]
);
propagate_export_meter!(
    "Propagated differential pressure.",
    rm_fluidfittings_differential_pressure_propagate,
    6,
    ricemath_fluid_fittings::flow::differential_pressure_propagate::<f64>,
    ["d", "d_o", "qm", "rho", "mu", "epsilon"]
);

/// Declares the plain `_propagate` exports of one module from a list.
macro_rules! propagate_list {
    ($($m:ident :: $f:ident, $export:ident, $n:literal, [$($a:literal),*];)*) => {
        $(propagate_export!(
            concat!("Propagated `", stringify!($f), "`."),
            $export,
            $n,
            ricemath_fluid_fittings::$m::$f::<f64>,
            [$($a),*]
        );)*
    };
}

propagate_list! {
    orifice::orifice_expansibility_propagate, rm_fluidfittings_orifice_expansibility_propagate, 5, ["d", "d_o", "p1", "p2", "kappa"];
    orifice::orifice_pressure_loss_propagate, rm_fluidfittings_orifice_pressure_loss_propagate, 4, ["d", "d_o", "c", "dp"];
    orifice::orifice_loss_coefficient_propagate, rm_fluidfittings_orifice_loss_coefficient_propagate, 3, ["d", "d_o", "c"];
    orifice::orifice_quarter_circle_coefficient_propagate, rm_fluidfittings_orifice_quarter_circle_coefficient_propagate, 2, ["d", "d_o"];
    orifice::orifice_coefficient_from_loss_propagate, rm_fluidfittings_orifice_coefficient_from_loss_propagate, 3, ["d", "d_o", "k"];
    bend::bend_rounded_propagate, rm_fluidfittings_bend_rounded_propagate, 4, ["d", "rc", "angle", "fd"];
    bend::bend_miter_propagate, rm_fluidfittings_bend_miter_propagate, 1, ["angle"];
    contraction::contraction_sudden_propagate, rm_fluidfittings_contraction_sudden_propagate, 2, ["d1", "d2"];
    contraction::contraction_rounded_propagate, rm_fluidfittings_contraction_rounded_propagate, 3, ["d1", "d2", "rc"];
    contraction::contraction_conical_propagate, rm_fluidfittings_contraction_conical_propagate, 4, ["d1", "d2", "angle", "fd"];
    contraction::contraction_beveled_propagate, rm_fluidfittings_contraction_beveled_propagate, 4, ["d1", "d2", "l", "angle"];
    diffuser::diffuser_conical_propagate, rm_fluidfittings_diffuser_conical_propagate, 4, ["d1", "d2", "angle", "fd"];
    diffuser::diffuser_curved_propagate, rm_fluidfittings_diffuser_curved_propagate, 3, ["d1", "d2", "l"];
    diffuser::diffuser_pipe_reducer_propagate, rm_fluidfittings_diffuser_pipe_reducer_propagate, 5, ["d1", "d2", "l", "fd1", "fd2"];
    entrance::entrance_rounded_propagate, rm_fluidfittings_entrance_rounded_propagate, 2, ["d", "rc"];
    entrance::entrance_angled_propagate, rm_fluidfittings_entrance_angled_propagate, 1, ["angle"];
    entrance::entrance_beveled_propagate, rm_fluidfittings_entrance_beveled_propagate, 3, ["d", "l", "angle"];
    entrance::entrance_beveled_orifice_propagate, rm_fluidfittings_entrance_beveled_orifice_propagate, 4, ["d", "d_o", "l", "angle"];
    entrance::entrance_distance_propagate, rm_fluidfittings_entrance_distance_propagate, 2, ["d", "t"];
    expansion::expansion_sudden_propagate, rm_fluidfittings_expansion_sudden_propagate, 2, ["d1", "d2"];
    nozzle::isa_1932_nozzle_coefficient_propagate, rm_fluidfittings_isa_1932_nozzle_coefficient_propagate, 3, ["d", "d_o", "re_d"];
    nozzle::long_radius_nozzle_coefficient_propagate, rm_fluidfittings_long_radius_nozzle_coefficient_propagate, 3, ["d", "d_o", "re_d"];
    nozzle::venturi_nozzle_coefficient_propagate, rm_fluidfittings_venturi_nozzle_coefficient_propagate, 2, ["d", "d_o"];
    nozzle::nozzle_expansibility_propagate, rm_fluidfittings_nozzle_expansibility_propagate, 5, ["d", "d_o", "p1", "p2", "kappa"];
    valve::cv_to_kv_propagate, rm_fluidfittings_cv_to_kv_propagate, 1, ["cv"];
    valve::kv_to_cv_propagate, rm_fluidfittings_kv_to_cv_propagate, 1, ["kv"];
    valve::k_to_kv_propagate, rm_fluidfittings_k_to_kv_propagate, 2, ["k", "d"];
    valve::kv_to_k_propagate, rm_fluidfittings_kv_to_k_propagate, 2, ["kv", "d"];
    valve::k_to_cv_propagate, rm_fluidfittings_k_to_cv_propagate, 2, ["k", "d"];
    valve::cv_to_k_propagate, rm_fluidfittings_cv_to_k_propagate, 2, ["cv", "d"];
}
