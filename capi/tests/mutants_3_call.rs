//! Exported-call regression checks, also linked against the `no_std` rlib.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, expansion};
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

fn check_status(actual: i32, expected: i32, kind: i32, name: &str) {
    assert_eq!(actual, expected);
    assert_eq!(actual & 255, kind);
    assert_eq!(capi::rm_fluidfittings_error_kind(actual), kind);
    // SAFETY: the export returns a static nul-terminated kind name.
    let text = unsafe { CStr::from_ptr(capi::rm_fluidfittings_error_kind_name(actual)) };
    assert_eq!(text.to_bytes(), name.as_bytes());
}

macro_rules! expansion_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given equal or increasing diameters, the exported call must run the core,
            // including the zero result at equality and a nonzero result away from it.
            let sentinel: $t = -123.0;
            let mut out = sentinel;
            for d2 in [1.0, 2.0] {
                let expected = expansion::expansion_sudden::<$t>(1.0, d2).unwrap();
                let mut detail = dirty_detail();
                // SAFETY: out and detail are separate, aligned, writable values.
                let code = unsafe { capi::$export(1.0, d2, &raw mut out, &raw mut detail) };
                check_status(code, 0, 0, "ok");
                assert_eq!(out.to_bits(), expected.to_bits());
                check_detail(&detail, 0, "", "");
            }

            // Given a reversed diameter pair, the error and unchanged output are visible
            // to the caller, rather than a successful default value.
            let error = expansion::expansion_sudden::<$t>(2.0, 1.0).unwrap_err();
            assert!(matches!(error, Error::InvalidInput { .. }));
            let (field, reason) = match error {
                Error::InvalidInput { name, reason } => (name, reason),
                _ => ("", ""),
            };
            out = sentinel;
            let mut detail = dirty_detail();
            // SAFETY: out and detail are separate, aligned, writable values.
            let code = unsafe { capi::$export(2.0, 1.0, &raw mut out, &raw mut detail) };
            check_status(code, 257, 1, "invalid_input");
            check_detail(&detail, code, field, reason);
            assert_eq!(out.to_bits(), sentinel.to_bits());

            // SAFETY: null out is supported; detail is aligned and writable.
            let code = unsafe { capi::$export(1.0, 2.0, core::ptr::null_mut(), &raw mut detail) };
            check_status(code, 772, 4, "null_pointer");
            check_detail(&detail, code, "out", "the pointer is null");

            // SAFETY: out is writable and null detail is supported.
            let code = unsafe { capi::$export(1.0, 2.0, &raw mut out, core::ptr::null_mut()) };
            check_status(code, 0, 0, "ok");
            assert_eq!(
                out.to_bits(),
                expansion::expansion_sudden::<$t>(1.0, 2.0)
                    .unwrap()
                    .to_bits()
            );
        }
    };
}

expansion_calls!(expansion_call_f64, f64, rm_fluidfittings_expansion_sudden);
expansion_calls!(
    expansion_call_f32,
    f32,
    rm_fluidfittings_expansion_sudden_f32
);
