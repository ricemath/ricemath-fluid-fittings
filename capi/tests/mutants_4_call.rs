//! Caller-visible checks for the std and directly linked `no_std` call paths.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, basis};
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
    // SAFETY: the exported function returns a static nul-terminated string.
    let actual = unsafe { CStr::from_ptr(capi::rm_fluidfittings_error_kind_name(code)) };
    assert_eq!(actual.to_bytes(), name.as_bytes());
}

macro_rules! pressure_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given boundary and nonzero inputs, when called through C, then
            // the output bits match the core and all old detail fields are cleared.
            for (k, v) in [(0.0, 3.0), (2.0, 0.0), (2.0, 3.0)] {
                let expected = basis::pressure_drop::<$t>(k, 1000.0, v).unwrap();
                let mut out: $t = -123.0;
                let mut detail = dirty_detail();
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { capi::$export(k, 1000.0, v, &raw mut out, &raw mut detail) };
                check_status(code, 0, 0, "ok");
                assert_eq!(out.to_bits(), expected.to_bits());
                check_detail(&detail, 0, "", "");
            }

            // Given density at its excluded zero bound, when called through C,
            // then the core error is preserved and output remains untouched.
            let error = basis::pressure_drop::<$t>(2.0, 0.0, 3.0).unwrap_err();
            let Error::InvalidInput { name, reason } = error else {
                panic!("expected an invalid density");
            };
            let sentinel: $t = -123.0;
            let mut out = sentinel;
            let mut detail = dirty_detail();
            // SAFETY: out and detail are separate aligned writable values.
            let code = unsafe { capi::$export(2.0, 0.0, 3.0, &raw mut out, &raw mut detail) };
            check_status(code, 513, 1, "invalid_input");
            check_detail(&detail, code, name, reason);
            assert_eq!(out.to_bits(), sentinel.to_bits());

            // Given null output, when called, then the pointer error takes priority.
            // SAFETY: null out is supported and detail is aligned and writable.
            let code = unsafe {
                // SAFETY: null out is supported and detail is aligned and writable.
                capi::$export(2.0, 0.0, 3.0, core::ptr::null_mut(), &raw mut detail)
            };
            check_status(code, 1028, 4, "null_pointer");
            check_detail(&detail, code, "out", "the pointer is null");

            // Given optional null detail, when called, then computation still runs.
            // SAFETY: out is aligned and writable; null detail is supported.
            let code = unsafe {
                // SAFETY: out is aligned and writable; null detail is supported.
                capi::$export(2.0, 1000.0, 3.0, &raw mut out, core::ptr::null_mut())
            };
            check_status(code, 0, 0, "ok");
            assert_eq!(
                out.to_bits(),
                basis::pressure_drop::<$t>(2.0, 1000.0, 3.0)
                    .unwrap()
                    .to_bits()
            );
        }
    };
}

pressure_calls!(pressure_call_f64, f64, rm_fluidfittings_pressure_drop);
pressure_calls!(pressure_call_f32, f32, rm_fluidfittings_pressure_drop_f32);

#[test]
fn every_exported_kind_name_and_mask() {
    // Given each defined kind, when position bits are present, then only the
    // low byte selects its exact kind and name.
    for (kind, name) in [
        (0, "ok"),
        (1, "invalid_input"),
        (2, "no_value"),
        (3, "no_convergence"),
        (4, "null_pointer"),
        (5, "panic"),
        (6, "unknown_error"),
        (255, "unknown"),
    ] {
        for position_bits in [0, 256, 1792] {
            let code = position_bits | kind;
            check_status(code, code, kind, name);
        }
    }
}
