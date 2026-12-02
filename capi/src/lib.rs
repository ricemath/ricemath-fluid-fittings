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
    ($doc:literal, $name:ident, $t:ty, $path:path, ($($a:ident),+)) => {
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
            unsafe { run(out, &[$(stringify!($a)),+], detail, || $path($($a),+)) }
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
    use core_crate as c;
    both!(
        rm_fluidfittings_cv_to_kv,
        rm_fluidfittings_cv_to_kv_f32,
        c::valve::cv_to_kv,
        (10.0)
    );
    both!(
        rm_fluidfittings_kv_to_cv,
        rm_fluidfittings_kv_to_cv_f32,
        c::valve::kv_to_cv,
        (8.0)
    );
    both!(
        rm_fluidfittings_k_to_kv,
        rm_fluidfittings_k_to_kv_f32,
        c::valve::k_to_kv,
        (0.5, 0.1)
    );
    both!(
        rm_fluidfittings_kv_to_k,
        rm_fluidfittings_kv_to_k_f32,
        c::valve::kv_to_k,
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

    #[test]
    fn error_inputs() {
        let mut out: f64 = 12345.0;
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_k_to_kv(-1.0, 0.1, &raw mut out, core::ptr::null_mut()) },
            257
        );
        assert_eq!(out.to_bits(), 12345.0_f64.to_bits());
        assert_eq!(
            // SAFETY: the pointers are null or valid for one write, as the callee requires.
            unsafe { rm_fluidfittings_k_to_kv(0.5, f64::NAN, &raw mut out, core::ptr::null_mut()) },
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
        assert_eq!(unsafe { rm_fluidfittings_k_to_kv(0.5, 0.1, n, n2) }, 772);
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
        ($t:ty, $max:expr, $d:expr, $cv_to_kv:ident, $kv_to_cv:ident, $k_to_kv:ident, $pd:ident) => {{
            let d: *mut D = $d;
            let mut out: $t = 12345.0;
            let o = &raw mut out;
            // SAFETY: `o` and `d` are valid for one write or null, as the callee requires.
            let r0 = unsafe { $k_to_kv(-1.0, 0.1, o, d) };
            // SAFETY: as above.
            let r1 = unsafe { $pd(0.5, 998.0, <$t>::NAN, o, d) };
            // SAFETY: as above.
            let r2 = unsafe { $kv_to_cv($max, o, d) };
            // SAFETY: `d` is valid or null; `out` is null on purpose.
            let r3 = unsafe { $cv_to_kv(10.0, core::ptr::null_mut(), d) };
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
        let want = [
            (257, "k", "must be finite and greater than 0"),
            (769, "v", "must be finite"),
            (2, "", "the result is not a finite value of the type"),
            (516, "out", "the pointer is null"),
        ];
        for f32_run in [false, true] {
            let mut ds = [junk(); 4];
            for (i, w) in want.iter().enumerate() {
                let slot: *mut D = ds.get_mut(i).unwrap();
                let (a, b);
                if f32_run {
                    a = four!(
                        f32,
                        f32::MAX,
                        slot,
                        rm_fluidfittings_cv_to_kv_f32,
                        rm_fluidfittings_kv_to_cv_f32,
                        rm_fluidfittings_k_to_kv_f32,
                        rm_fluidfittings_pressure_drop_f32
                    );
                    b = four!(
                        f32,
                        f32::MAX,
                        core::ptr::null_mut(),
                        rm_fluidfittings_cv_to_kv_f32,
                        rm_fluidfittings_kv_to_cv_f32,
                        rm_fluidfittings_k_to_kv_f32,
                        rm_fluidfittings_pressure_drop_f32
                    );
                } else {
                    a = four!(
                        f64,
                        f64::MAX,
                        slot,
                        rm_fluidfittings_cv_to_kv,
                        rm_fluidfittings_kv_to_cv,
                        rm_fluidfittings_k_to_kv,
                        rm_fluidfittings_pressure_drop
                    );
                    b = four!(
                        f64,
                        f64::MAX,
                        core::ptr::null_mut(),
                        rm_fluidfittings_cv_to_kv,
                        rm_fluidfittings_kv_to_cv,
                        rm_fluidfittings_k_to_kv,
                        rm_fluidfittings_pressure_drop
                    );
                }
                assert_eq!(a, b);
                assert_eq!(a.get(i).copied(), Some(w.0));
            }
            // each call above wrote slot i with the results of all four calls; the last write
            // wins, so check each call alone below
            for (i, w) in want.iter().enumerate() {
                let mut dd = junk();
                let r = if f32_run {
                    four!(
                        f32,
                        f32::MAX,
                        &raw mut dd,
                        rm_fluidfittings_cv_to_kv_f32,
                        rm_fluidfittings_kv_to_cv_f32,
                        rm_fluidfittings_k_to_kv_f32,
                        rm_fluidfittings_pressure_drop_f32
                    )
                } else {
                    four!(
                        f64,
                        f64::MAX,
                        &raw mut dd,
                        rm_fluidfittings_cv_to_kv,
                        rm_fluidfittings_kv_to_cv,
                        rm_fluidfittings_k_to_kv,
                        rm_fluidfittings_pressure_drop
                    )
                };
                // the last call (null out) wrote the struct
                check_one(&dd, 516, "out", "the pointer is null");
                assert_eq!(r.get(i).copied(), Some(w.0));
            }
        }
    }

    #[test]
    fn each_call_fills_its_struct() {
        let mut o = 12345.0_f64;
        let mut d = junk();
        // SAFETY: `o` and `d` are valid for one write, as the callee requires.
        let c = unsafe { rm_fluidfittings_k_to_kv(-1.0, 0.1, &raw mut o, &raw mut d) };
        check_one(&d, c, "k", "must be finite and greater than 0");
        let mut d = junk();
        // SAFETY: as above.
        let c =
            unsafe { rm_fluidfittings_pressure_drop(0.5, 998.0, f64::NAN, &raw mut o, &raw mut d) };
        check_one(&d, c, "v", "must be finite");
        let mut d = junk();
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_kv_to_cv(f64::MAX, &raw mut o, &raw mut d) };
        check_one(&d, c, "", "the result is not a finite value of the type");
        let mut d = junk();
        let mut o32 = 12345.0_f32;
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_kv_to_cv_f32(f32::MAX, &raw mut o32, &raw mut d) };
        check_one(&d, c, "", "the result is not a finite value of the type");
        let mut d = junk();
        // SAFETY: `d` is valid; `out` is null on purpose.
        let c = unsafe { rm_fluidfittings_cv_to_kv(10.0, core::ptr::null_mut(), &raw mut d) };
        check_one(&d, c, "out", "the pointer is null");
        assert_eq!(o.to_bits(), 12345.0_f64.to_bits());
    }

    #[test]
    fn success_zeroes() {
        let mut d = junk();
        let mut o = 0.0_f64;
        // SAFETY: `o` and `d` are valid for one write.
        let c = unsafe { rm_fluidfittings_k_to_kv(0.5, 0.1, &raw mut o, &raw mut d) };
        assert_eq!(c, 0);
        assert_eq!(d, ZERO_DETAIL);
        let mut d = junk();
        let mut o = 0.0_f32;
        // SAFETY: as above.
        let c = unsafe { rm_fluidfittings_k_to_kv_f32(0.5, 0.1, &raw mut o, &raw mut d) };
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
                            0 => unsafe { rm_fluidfittings_k_to_kv(-1.0, 0.1, po, pd) },
                            // SAFETY: as above.
                            1 => unsafe {
                                rm_fluidfittings_pressure_drop(0.5, 998.0, f64::NAN, po, pd)
                            },
                            // SAFETY: as above.
                            2 => unsafe { rm_fluidfittings_kv_to_cv(f64::MAX, po, pd) },
                            // SAFETY: as above; `out` is null on purpose.
                            _ => unsafe {
                                rm_fluidfittings_cv_to_kv(10.0, core::ptr::null_mut(), pd)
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
