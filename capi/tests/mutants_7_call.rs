//! Regression coverage for the call helper in both feature modes.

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

fn check_text<const N: usize>(actual: &[c_char; N], expected: &str) {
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

#[test]
fn given_core_values_when_called_then_output_bits_and_success_details_match() {
    // Include a small positive input and a nonzero result that Default cannot supply.
    for input in [f64::MIN_POSITIVE, 10.0] {
        let mut out = -1.0_f64;
        let mut detail = dirty_detail();
        // SAFETY: output and detail are separate, aligned writable values.
        let code = unsafe { ffi::rm_fluidfittings_cv_to_kv(input, &raw mut out, &raw mut detail) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            core_crate::valve::cv_to_kv(input).unwrap().to_bits()
        );
        check_detail(&detail, 0, "", "");
    }
    for input in [f32::MIN_POSITIVE, 10.0] {
        let mut out = -1.0_f32;
        let mut detail = dirty_detail();
        // SAFETY: output and detail are separate, aligned writable values.
        let code =
            unsafe { ffi::rm_fluidfittings_cv_to_kv_f32(input, &raw mut out, &raw mut detail) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            core_crate::valve::cv_to_kv(input).unwrap().to_bits()
        );
        check_detail(&detail, 0, "", "");
    }
}

#[test]
fn given_invalid_boundary_when_called_then_core_error_and_output_are_preserved() {
    for input in [0.0, -1.0, f64::NAN] {
        let error = core_crate::valve::k_to_kv(input, 0.1).unwrap_err();
        let (name, reason) = match error {
            core_crate::Error::InvalidInput { name, reason } => Some((name, reason)),
            _ => None,
        }
        .unwrap();
        let mut out = -7.0_f64;
        let mut detail = dirty_detail();
        // SAFETY: output and detail are separate, aligned writable values.
        let code =
            unsafe { ffi::rm_fluidfittings_k_to_kv(input, 0.1, &raw mut out, &raw mut detail) };
        assert_eq!(code, 257);
        assert_eq!(ffi::rm_fluidfittings_error_kind(code), 1);
        assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
        check_detail(&detail, code, name, reason);
    }
}

#[test]
fn given_null_output_when_called_then_error_identifies_the_output_argument() {
    let mut detail = dirty_detail();
    // SAFETY: null output is supported; detail is aligned and writable.
    let code =
        unsafe { ffi::rm_fluidfittings_cv_to_kv(10.0, core::ptr::null_mut(), &raw mut detail) };
    assert_eq!(code, 516);
    assert_eq!(ffi::rm_fluidfittings_error_kind(code), 4);
    check_detail(&detail, code, "out", "the pointer is null");
}

#[test]
fn given_packed_codes_when_decoded_then_each_kind_has_its_exact_name() {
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
        for position_bits in [0, 256, 768] {
            let code = position_bits + kind;
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
            // SAFETY: the exported helper returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
    }
}
