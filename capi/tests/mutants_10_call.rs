//! Regression coverage for calls that alternate between success and core errors.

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

macro_rules! call_sequence {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given a reused detail, when success and failures alternate, then
            // every result reflects this call and preserves output on failure.
            let mut detail = dirty_detail();
            let mut out: $t = -7.0;
            for input in [
                <$t>::MIN_POSITIVE,
                <$t>::MAX,
                1.0,
                0.0,
                2.0,
                -0.0,
                <$t>::NAN,
                <$t>::INFINITY,
                3.0,
            ] {
                let before = out.to_bits();
                let expected = core_crate::valve::kv_to_cv(input);
                // SAFETY: output and detail are separate, aligned writable values.
                let code = unsafe { ffi::$export(input, &raw mut out, &raw mut detail) };
                match expected {
                    Ok(value) => {
                        assert_eq!(code, 0);
                        assert_eq!(out.to_bits(), value.to_bits());
                        check_detail(&detail, 0, "", "");
                    }
                    Err(error) => {
                        let (kind, field, reason) = match error {
                            core_crate::Error::InvalidInput { name, reason } => {
                                Some((1, name, reason))
                            }
                            core_crate::Error::NoValue { reason } => Some((2, "", reason)),
                            _ => None,
                        }
                        .unwrap();
                        assert_eq!(code, if kind == 1 { 257 } else { 2 });
                        assert_eq!(code, ffi::error_code(&error, &["kv"]));
                        assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
                        assert_eq!(out.to_bits(), before);
                        check_detail(&detail, code, field, reason);
                    }
                }
            }
        }
    };
}

call_sequence!(
    given_f64_sequence_when_called_then_results_match_core,
    f64,
    rm_fluidfittings_kv_to_cv
);
call_sequence!(
    given_f32_sequence_when_called_then_results_match_core,
    f32,
    rm_fluidfittings_kv_to_cv_f32
);

#[test]
fn given_null_output_and_invalid_input_when_called_then_null_error_takes_priority() {
    let mut detail = dirty_detail();
    // SAFETY: null output is supported; detail is aligned and writable.
    let code =
        unsafe { ffi::rm_fluidfittings_kv_to_cv(f64::NAN, core::ptr::null_mut(), &raw mut detail) };
    assert_eq!(code, 516);
    assert_eq!(ffi::rm_fluidfittings_error_kind(code), 4);
    check_detail(&detail, code, "out", "the pointer is null");
}

#[test]
fn given_packed_codes_when_named_then_all_kinds_have_exact_c_strings() {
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
        let code = 512 + kind;
        assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
        // SAFETY: the exported name has static, nul-terminated storage.
        let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
        assert_eq!(actual.to_bytes(), name.as_bytes());
        assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
    }
}
