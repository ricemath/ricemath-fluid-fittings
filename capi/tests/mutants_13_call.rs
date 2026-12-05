//! Exported-call regression tests for both std and `no_std` feature configurations.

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

macro_rules! conversion_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given valid, boundary and nonfinite inputs, when C calls the core,
            // then it returns the core result bits or preserves output on error.
            let mut out: $t = -7.0;
            let mut detail = dirty_detail();
            for cv in [2.0, -0.0, -1.0, <$t>::NAN, <$t>::INFINITY, 4.0] {
                let before = out.to_bits();
                let expected = core_crate::valve::cv_to_kv(cv);
                // SAFETY: output and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(cv, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = match expected {
                    Ok(value) => {
                        assert_eq!(out.to_bits(), value.to_bits());
                        Some((0, "", ""))
                    }
                    Err(core_crate::Error::InvalidInput { name, reason }) => {
                        assert_eq!(name, "cv");
                        assert_eq!(out.to_bits(), before);
                        Some((257, name, reason))
                    }
                    Err(_) => None,
                }
                .unwrap();
                assert_eq!(code, expected_code);
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), expected_code & 255);
                check_detail(&detail, code, field, reason);
            }
            // Given a null output and invalid input, when called, then the
            // pointer error takes priority over the core argument error.
            // SAFETY: null output is supported; detail is aligned and writable.
            let code = unsafe { ffi::$export(-1.0, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 516);
            check_detail(&detail, code, "out", "the pointer is null");
            // Given null detail, when called, then the core result is still written.
            // SAFETY: output is aligned and writable; null detail is supported.
            let code = unsafe { ffi::$export(2.0, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                out.to_bits(),
                core_crate::valve::cv_to_kv::<$t>(2.0).unwrap().to_bits()
            );
        }
    };
}

conversion_calls!(
    given_f64_inputs_when_called_then_closure_results_reach_c,
    f64,
    rm_fluidfittings_cv_to_kv
);
conversion_calls!(
    given_f32_inputs_when_called_then_closure_results_reach_c,
    f32,
    rm_fluidfittings_cv_to_kv_f32
);

#[test]
fn given_packed_codes_when_decoded_then_all_kind_names_are_exact() {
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
        for position_bits in [0, 256, 1024] {
            let code = position_bits + kind;
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
            // SAFETY: the export returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
            assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
        }
    }
}
