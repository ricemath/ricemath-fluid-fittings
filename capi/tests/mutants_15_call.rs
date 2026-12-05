//! C caller regression checks for closure result forwarding.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings as core_crate;
use ricemath_fluid_fittings_capi as ffi;

fn dirty_detail() -> ffi::RmFluidfittingsErrorDetail {
    ffi::RmFluidfittingsErrorDetail {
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

fn check_text(actual: &[c_char], expected: &str) {
    let bytes: Vec<_> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
    assert_eq!(actual.last(), Some(&0));
}

fn check_detail(detail: &ffi::RmFluidfittingsErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    check_text(&detail.field, field);
    check_text(&detail.reason, reason);
}

macro_rules! valve_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given nonzero, boundary and invalid inputs, when exported calls run,
            // then C observes the core result bits or its exact error detail.
            for cv in [7.0, 0.0, -1.0, <$t>::NAN, <$t>::INFINITY] {
                let sentinel: $t = -7.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                let expected = core_crate::valve::cv_to_kv(cv);
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(cv, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = match expected {
                    Ok(value) => {
                        assert_eq!(out.to_bits(), value.to_bits());
                        Some((0, "", ""))
                    }
                    Err(core_crate::Error::InvalidInput { name, reason }) => {
                        assert_eq!(out.to_bits(), sentinel.to_bits());
                        assert_eq!(name, "cv");
                        Some((257, name, reason))
                    }
                    Err(_) => None,
                }
                .unwrap();
                assert_eq!(code, expected_code);
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
                check_detail(&detail, code, field, reason);
            }
            let mut detail = dirty_detail();
            // Given null output, when input is also invalid, then null wins.
            // SAFETY: null output is supported and detail is writable.
            let code = unsafe { ffi::$export(-1.0, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 516);
            check_detail(&detail, code, "out", "the pointer is null");
            let mut out: $t = -7.0;
            // Given null detail, when a valid call runs, then its value survives.
            // SAFETY: out is writable and null detail is supported.
            let code = unsafe { ffi::$export(7.0, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                out.to_bits(),
                core_crate::valve::cv_to_kv::<$t>(7.0).unwrap().to_bits()
            );
        }
    };
}

valve_calls!(
    given_f64_inputs_when_called_then_core_result_is_forwarded,
    f64,
    rm_fluidfittings_cv_to_kv
);
valve_calls!(
    given_f32_inputs_when_called_then_core_result_is_forwarded,
    f32,
    rm_fluidfittings_cv_to_kv_f32
);

#[test]
fn given_each_kind_when_decoded_then_numeric_kind_and_name_match() {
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
        for code in [kind, 768 + kind] {
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
            // SAFETY: the export returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
            assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
        }
    }
}
