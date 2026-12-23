//! The optional `_propagate` exports of the C library: correlated propagation of the
//! uncertainty of the inputs through one function, with an optional gradient.
//!
//! Each export flattens the real inputs in the order of the plain call. Nothing is written to an
//! output buffer unless the whole call succeeds.

use super::{
    Fault, RM_FLUIDFITTINGS_INVALID_INPUT, RM_FLUIDFITTINGS_NO_VALUE,
    RM_FLUIDFITTINGS_NULL_POINTER, RM_FLUIDFITTINGS_UNKNOWN_ERROR, RmFluidfittingsErrorDetail,
    fault_of, finish, with_position,
};
use ricemath_fluid_fittings::uncertain::{Propagated, UncertainError};

/// The 0-based position of an input name.
fn position(input: &str, names: &[&str]) -> Option<usize> {
    names.iter().position(|n| *n == input)
}

fn fault_of_uncertain(e: &UncertainError, names: &[&str]) -> Fault {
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
}

macro_rules! propagate_export {
    ($doc:literal, $name:ident, $n:literal, $path:path, [$($a:literal),*]) => {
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
