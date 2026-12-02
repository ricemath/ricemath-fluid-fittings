//! A thin C layer over `ricemath-fluid-fittings`. It has no formula of its own: each C function
//! calls the core function with the same arguments, returns an `int32_t` status code and writes
//! its value through an out pointer. The code is 0, or `kind + 256 * (k + 1)` where `k` is the
//! 0-based position of the named argument. The library keeps no state. Without the feature `std`
//! it is `no_std`.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_fluid_fittings::Error;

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

/// Shared body of every exported function.
///
/// # Safety
/// `out` must be null or aligned and writable for one value.
unsafe fn run<T>(out: *mut T, names: &[&str], f: impl FnOnce() -> Result<T, Error>) -> i32 {
    if out.is_null() {
        return with_position(RM_FLUIDFITTINGS_NULL_POINTER, Some(names.len()));
    }
    match call(f) {
        Err(()) => RM_FLUIDFITTINGS_PANIC,
        Ok(Err(e)) => error_code(&e, names),
        Ok(Ok(v)) => {
            // SAFETY: `out` is not null and the caller promises it is aligned and writable.
            unsafe { out.write(v) };
            RM_FLUIDFITTINGS_OK
        }
    }
}

macro_rules! export {
    ($doc:literal, $name:ident, $t:ty, $path:path, ($($a:ident),+)) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or aligned and writable for one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: $t,)+ out: *mut $t) -> i32 {
            // SAFETY: the contract of `out` is the contract of this function.
            unsafe { run(out, &[$(stringify!($a)),+], || $path($($a),+)) }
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

f1!(
    "Kv from Cv; m^3/h.",
    rm_fluidfittings_cv_to_kv,
    rm_fluidfittings_cv_to_kv_f32,
    ricemath_fluid_fittings::valve::cv_to_kv,
    cv
);
f1!(
    "Cv from Kv; US gal/min.",
    rm_fluidfittings_kv_to_cv,
    rm_fluidfittings_kv_to_cv_f32,
    ricemath_fluid_fittings::valve::kv_to_cv,
    kv
);
f2!(
    "Kv from K and the pipe diameter; m^3/h.",
    rm_fluidfittings_k_to_kv,
    rm_fluidfittings_k_to_kv_f32,
    ricemath_fluid_fittings::valve::k_to_kv,
    k,
    d
);
f2!(
    "K from Kv and the pipe diameter; dimensionless K.",
    rm_fluidfittings_kv_to_k,
    rm_fluidfittings_kv_to_k_f32,
    ricemath_fluid_fittings::valve::kv_to_k,
    kv,
    d
);
f2!(
    "Cv from K and the pipe diameter; US gal/min.",
    rm_fluidfittings_k_to_cv,
    rm_fluidfittings_k_to_cv_f32,
    ricemath_fluid_fittings::valve::k_to_cv,
    k,
    d
);
f2!(
    "K from Cv and the pipe diameter; dimensionless K.",
    rm_fluidfittings_cv_to_k,
    rm_fluidfittings_cv_to_k_f32,
    ricemath_fluid_fittings::valve::cv_to_k,
    cv,
    d
);
f3!(
    "K on a new diameter basis; dimensionless K.",
    rm_fluidfittings_change_k_basis,
    rm_fluidfittings_change_k_basis_f32,
    ricemath_fluid_fittings::basis::change_k_basis,
    k1,
    d1,
    d2
);
f3!(
    "Pressure drop from K, density and velocity; Pa.",
    rm_fluidfittings_pressure_drop,
    rm_fluidfittings_pressure_drop_f32,
    ricemath_fluid_fittings::basis::pressure_drop,
    k,
    rho,
    v
);
f3!(
    "K from pressure drop, density and velocity; dimensionless K.",
    rm_fluidfittings_k_from_pressure_drop,
    rm_fluidfittings_k_from_pressure_drop_f32,
    ricemath_fluid_fittings::basis::k_from_pressure_drop,
    dp,
    rho,
    v
);
f2!(
    "K of a sudden expansion from inlet and outlet diameters; dimensionless K.",
    rm_fluidfittings_expansion_sudden,
    rm_fluidfittings_expansion_sudden_f32,
    ricemath_fluid_fittings::expansion::expansion_sudden,
    d1,
    d2
);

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
    use super::*;
    use core::ffi::CStr;
    use ricemath_fluid_fittings as core_crate;

    const MARK: u64 = 12345;

    macro_rules! same_bits {
        ($test:ident, $t:ty, $f:ident, $($core:ident)::+, ($($x:expr),+)) => {
            #[test]
            fn $test() {
                let mut out: $t = 12345.0;
                // SAFETY: the pointers are null or valid for one write, as the callee requires.
                let st = unsafe { $f($($x,)+ &mut out) };
                assert_eq!(st, 0);
                let want = $($core)::+::<$t>($($x),+).unwrap();
                assert_eq!(out.to_bits(), want.to_bits());
            }
        };
    }
    macro_rules! both {
        ($a:ident, $b:ident, $f:ident, $f32:ident, $($core:ident)::+, $args:tt) => {
            same_bits!($a, f64, $f, $($core)::+, $args);
            same_bits!($b, f32, $f32, $($core)::+, $args);
        };
    }
    both!(
        t1,
        t1f,
        rm_fluidfittings_cv_to_kv,
        rm_fluidfittings_cv_to_kv_f32,
        core_crate::valve::cv_to_kv,
        (10.0)
    );
    both!(
        t2,
        t2f,
        rm_fluidfittings_kv_to_cv,
        rm_fluidfittings_kv_to_cv_f32,
        core_crate::valve::kv_to_cv,
        (8.0)
    );
    both!(
        t3,
        t3f,
        rm_fluidfittings_k_to_kv,
        rm_fluidfittings_k_to_kv_f32,
        core_crate::valve::k_to_kv,
        (0.5, 0.1)
    );
    both!(
        t4,
        t4f,
        rm_fluidfittings_kv_to_k,
        rm_fluidfittings_kv_to_k_f32,
        core_crate::valve::kv_to_k,
        (8.0, 0.1)
    );
    both!(
        t5,
        t5f,
        rm_fluidfittings_k_to_cv,
        rm_fluidfittings_k_to_cv_f32,
        core_crate::valve::k_to_cv,
        (0.5, 0.1)
    );
    both!(
        t6,
        t6f,
        rm_fluidfittings_cv_to_k,
        rm_fluidfittings_cv_to_k_f32,
        core_crate::valve::cv_to_k,
        (10.0, 0.1)
    );
    both!(
        t7,
        t7f,
        rm_fluidfittings_change_k_basis,
        rm_fluidfittings_change_k_basis_f32,
        core_crate::basis::change_k_basis,
        (0.5, 0.1, 0.05)
    );
    both!(
        t8,
        t8f,
        rm_fluidfittings_pressure_drop,
        rm_fluidfittings_pressure_drop_f32,
        core_crate::basis::pressure_drop,
        (0.5, 998.0, 2.0)
    );
    both!(
        t9,
        t9f,
        rm_fluidfittings_k_from_pressure_drop,
        rm_fluidfittings_k_from_pressure_drop_f32,
        core_crate::basis::k_from_pressure_drop,
        (1000.0, 998.0, 2.0)
    );
    both!(
        t10,
        t10f,
        rm_fluidfittings_expansion_sudden,
        rm_fluidfittings_expansion_sudden_f32,
        core_crate::expansion::expansion_sudden,
        (0.05, 0.1)
    );

    #[test]
    fn error_inputs() {
        let mut out: f64 = 12345.0;
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_k_to_kv(-1.0, 0.1, &raw mut out) },
            257
        );
        assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_k_to_kv(0.5, f64::NAN, &raw mut out) },
            513
        );
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_pressure_drop(0.5, 998.0, f64::NAN, &raw mut out) },
            769
        );
        assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
        let _ = MARK;
    }

    #[test]
    fn null_out() {
        let n = core::ptr::null_mut();
        // SAFETY: the pointers are null or valid for one write, as the callee requires.
        assert_eq!(unsafe { rm_fluidfittings_cv_to_kv(10.0, n) }, 516);
        // SAFETY: the pointers are null or valid for one write, as the callee requires.
        assert_eq!(unsafe { rm_fluidfittings_k_to_kv(0.5, 0.1, n) }, 772);
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_pressure_drop(0.5, 998.0, 2.0, n) },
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
}
