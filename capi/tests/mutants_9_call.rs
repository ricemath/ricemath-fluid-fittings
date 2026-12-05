//! Observable C-call behavior with and without the `std` feature.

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

#[test]
fn given_valid_inputs_when_called_then_both_precisions_match_core_bits() {
    for input in [f64::MIN_POSITIVE, 10.0] {
        let mut out = -7.0_f64;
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
        let mut out = -7.0_f32;
        // SAFETY: output is aligned and writable; a null detail is supported.
        let code = unsafe {
            ffi::rm_fluidfittings_cv_to_kv_f32(input, &raw mut out, core::ptr::null_mut())
        };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            core_crate::valve::cv_to_kv(input).unwrap().to_bits()
        );
    }
}

#[test]
fn given_zero_diameter_when_called_then_core_error_preserves_output() {
    let error = core_crate::valve::k_to_kv(1.0_f64, 0.0).unwrap_err();
    let (field, reason) = match error {
        core_crate::Error::InvalidInput { name, reason } => Some((name, reason)),
        _ => None,
    }
    .unwrap();
    let mut out = -7.0_f64;
    let mut detail = dirty_detail();
    // SAFETY: output and detail are separate, aligned writable values.
    let code = unsafe { ffi::rm_fluidfittings_k_to_kv(1.0, 0.0, &raw mut out, &raw mut detail) };
    assert_eq!(code, 513);
    assert_eq!(ffi::rm_fluidfittings_error_kind(code), 1);
    assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
    check_detail(&detail, code, field, reason);
}

#[test]
fn given_null_output_when_called_then_detail_names_output_position() {
    let mut detail = dirty_detail();
    // SAFETY: null output is supported; detail is aligned and writable.
    let code =
        unsafe { ffi::rm_fluidfittings_k_to_kv(1.0, 0.1, core::ptr::null_mut(), &raw mut detail) };
    assert_eq!(code, 772);
    assert_eq!(ffi::rm_fluidfittings_error_kind(code), 4);
    check_detail(&detail, code, "out", "the pointer is null");
}

#[test]
fn given_packed_codes_when_decoded_then_kinds_and_names_are_exact() {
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
        for position in [0, 256, 768] {
            let code = position + kind;
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
            // SAFETY: the exported function returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
    }
}
