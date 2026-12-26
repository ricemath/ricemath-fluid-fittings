//! Expansion calls preserve core results and errors through either `call` implementation.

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

fn check_status(code: i32, expected: i32, kind: i32, name: &str) {
    assert_eq!(code, expected);
    assert_eq!(code & 255, kind);
    assert_eq!(capi::rm_fluidfittings_error_kind(code), kind);
    // SAFETY: the export returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_fluidfittings_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

macro_rules! expansion_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given a strict expansion and equal-diameter boundary, when called
            // through C, then result bits match the core and old detail clears.
            for (d1, d2) in [(0.05, 0.1), (0.1, 0.1)] {
                let expected = expansion::expansion_sudden::<$t>(d1, d2).unwrap();
                let mut out: $t = -123.0;
                let mut detail = dirty_detail();
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { capi::$export(d1, d2, &raw mut out, &raw mut detail) };
                check_status(code, 0, 0, "ok");
                assert_eq!(out.to_bits(), expected.to_bits());
                check_detail(&detail, 0, "", "");
            }

            // Given either diameter at zero or a reversed diameter ratio, when
            // called through C, then the first core error and output bits survive.
            for (d1, d2, expected_code) in [(0.0, 0.1, 257), (0.1, 0.0, 513), (0.2, 0.1, 257)] {
                let error = expansion::expansion_sudden::<$t>(d1, d2).unwrap_err();
                let Error::InvalidInput { name, reason } = error else {
                    panic!("expected an invalid diameter");
                };
                let sentinel: $t = -123.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { capi::$export(d1, d2, &raw mut out, &raw mut detail) };
                check_status(code, expected_code, 1, "invalid_input");
                check_detail(&detail, code, name, reason);
                assert_eq!(out.to_bits(), sentinel.to_bits());
            }

            // Given null output and invalid inputs, when called, then null wins.
            let mut detail = dirty_detail();
            // SAFETY: null output is supported and detail is aligned and writable.
            let code = unsafe { capi::$export(0.0, 0.0, core::ptr::null_mut(), &raw mut detail) };
            check_status(code, 772, 4, "null_pointer");
            check_detail(&detail, code, "out", "the pointer is null");

            // Given null detail, when called, then the core result still arrives.
            let mut out: $t = -123.0;
            // SAFETY: out is aligned and writable and null detail is supported.
            let code = unsafe { capi::$export(0.05, 0.1, &raw mut out, core::ptr::null_mut()) };
            check_status(code, 0, 0, "ok");
            assert_eq!(
                out.to_bits(),
                expansion::expansion_sudden::<$t>(0.05, 0.1)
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
