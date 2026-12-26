//! Caller-visible conversion results and errors for both implementations of `call`.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, valve};
use ricemath_fluid_fittings_capi as capi;

type Detail = capi::RmFluidfittingsErrorDetail;

fn dirty_detail() -> Detail {
    Detail {
        code: -1,
        set: u32::MAX,
        expected: 1,
        found: 2,
        index: 3,
        expected_value: 4.0,
        found_value: 5.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn check_text(actual: &[c_char], expected: &str) {
    let bytes: Vec<_> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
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

fn check_status(code: i32, expected: i32, kind: i32, name: &str) {
    assert_eq!(code, expected);
    assert_eq!(code & 255, kind);
    assert_eq!(capi::rm_fluidfittings_error_kind(code), kind);
    // SAFETY: the export returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_fluidfittings_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

macro_rules! conversion_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given valid inputs including the smallest positive normal value,
            // when converted through C, then bits match the core and detail clears.
            for kv in [0.001, 1.0, 10.0] {
                let expected = valve::k_to_cv::<$t>(kv, 0.1).unwrap();
                let mut out: $t = -123.0;
                let mut detail = dirty_detail();
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { capi::$export(kv, 0.1, &raw mut out, &raw mut detail) };
                check_status(code, 0, 0, "ok");
                assert_eq!(out.to_bits(), expected.to_bits());
                check_detail(&detail, 0, "", "");
            }

            // Given zero or an overflowing conversion, when called through C,
            // then the core error survives and the output bits remain untouched.
            for kv in [0.0, <$t>::MIN_POSITIVE] {
                let error = valve::k_to_cv::<$t>(kv, 0.1).unwrap_err();
                let (expected_code, kind, kind_name, field, reason) = match error {
                    Error::InvalidInput { name, reason } => (257, 1, "invalid_input", name, reason),
                    Error::NoValue { reason } => (2, 2, "no_value", "", reason),
                    _ => panic!("unexpected conversion error"),
                };
                let sentinel: $t = -123.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { capi::$export(kv, 0.1, &raw mut out, &raw mut detail) };
                check_status(code, expected_code, kind, kind_name);
                check_detail(&detail, code, field, reason);
                assert_eq!(out.to_bits(), sentinel.to_bits());
            }

            // Given null output and an invalid input, when called, then null wins.
            let mut detail = dirty_detail();
            // SAFETY: null output is supported and detail is aligned and writable.
            let code = unsafe { capi::$export(0.0, 0.1, core::ptr::null_mut(), &raw mut detail) };
            check_status(code, 772, 4, "null_pointer");
            check_detail(&detail, code, "out", "the pointer is null");

            // Given null detail, when called, then the core result still arrives.
            let mut out: $t = -123.0;
            // SAFETY: out is aligned and writable and null detail is supported.
            let code = unsafe { capi::$export(10.0, 0.1, &raw mut out, core::ptr::null_mut()) };
            check_status(code, 0, 0, "ok");
            assert_eq!(
                out.to_bits(),
                valve::k_to_cv::<$t>(10.0, 0.1).unwrap().to_bits()
            );
        }
    };
}

conversion_calls!(conversion_call_f64, f64, rm_fluidfittings_k_to_cv);
conversion_calls!(conversion_call_f32, f32, rm_fluidfittings_k_to_cv_f32);
