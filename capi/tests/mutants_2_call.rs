//! C caller checks for both the std and `no_std` call paths.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, valve};
use ricemath_fluid_fittings_capi as capi;

type Detail = capi::RmFluidfittingsErrorDetail;

fn dirty_detail() -> Detail {
    Detail {
        code: -1,
        set: 31,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: 4.0,
        found_value: 5.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn check_detail(detail: &Detail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    check_text(&detail.field, field);
    check_text(&detail.reason, reason);
}

fn check_text(actual: &[c_char], expected: &str) {
    let bytes: Vec<u8> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
}

fn check_status(code: i32, expected: i32, kind: i32, name: &str) {
    assert_eq!(code, expected);
    assert_eq!(capi::rm_fluidfittings_error_kind(code), kind);
    // SAFETY: the exported function returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_fluidfittings_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

macro_rules! call_checks {
    ($test:ident, $t:ty, $convert:ident, $overflow:ident) => {
        #[test]
        fn $test() {
            let mut out: $t = 12345.0;
            let mut detail = dirty_detail();
            // SAFETY: out and detail are separate, aligned, writable values.
            let code = unsafe { capi::$convert(10.0, 0.1, &raw mut out, &raw mut detail) };
            check_status(code, 0, 0, "ok");
            assert_eq!(
                out.to_bits(),
                valve::cv_to_k::<$t>(10.0, 0.1).unwrap().to_bits()
            );
            check_detail(&detail, 0, "", "");

            // Zero is exactly the excluded lower bound for cv.
            let error = valve::cv_to_k::<$t>(0.0, 0.1).unwrap_err();
            assert!(matches!(error, Error::InvalidInput { .. }));
            let (name, reason) = match error {
                Error::InvalidInput { name, reason } => (name, reason),
                _ => ("", ""),
            };
            out = 12345.0;
            detail = dirty_detail();
            // SAFETY: out and detail are separate, aligned, writable values.
            let code = unsafe { capi::$convert(0.0, 0.1, &raw mut out, &raw mut detail) };
            check_status(code, 257, 1, "invalid_input");
            check_detail(&detail, code, name, reason);
            assert_eq!(out.to_bits(), <$t>::from(12345_u16).to_bits());

            let error = valve::k_to_cv::<$t>(<$t>::MIN_POSITIVE, 0.1).unwrap_err();
            assert!(matches!(error, Error::NoValue { .. }));
            let reason = match error {
                Error::NoValue { reason } => reason,
                _ => "",
            };
            detail = dirty_detail();
            let code =
                // SAFETY: out and detail are separate, aligned, writable values.
                unsafe { capi::$overflow(<$t>::MIN_POSITIVE, 0.1, &raw mut out, &raw mut detail) };
            check_status(code, 2, 2, "no_value");
            check_detail(&detail, code, "", reason);
            assert_eq!(out.to_bits(), <$t>::from(12345_u16).to_bits());

            detail = dirty_detail();
            // SAFETY: null out is supported; detail is aligned and writable.
            let code = unsafe { capi::$convert(10.0, 0.1, core::ptr::null_mut(), &raw mut detail) };
            check_status(code, 772, 4, "null_pointer");
            check_detail(&detail, code, "out", "the pointer is null");

            // SAFETY: out is writable and null detail is supported.
            let code = unsafe { capi::$convert(10.0, 0.1, &raw mut out, core::ptr::null_mut()) };
            check_status(code, 0, 0, "ok");
            assert_eq!(
                out.to_bits(),
                valve::cv_to_k::<$t>(10.0, 0.1).unwrap().to_bits()
            );
        }
    };
}

call_checks!(
    calls_match_core_f64,
    f64,
    rm_fluidfittings_cv_to_k,
    rm_fluidfittings_k_to_cv
);
call_checks!(
    calls_match_core_f32,
    f32,
    rm_fluidfittings_cv_to_k_f32,
    rm_fluidfittings_k_to_cv_f32
);
