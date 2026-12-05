//! Regression coverage for the `call` helper through exported functions.

use core::ffi::CStr;
use ricemath_fluid_fittings as core_crate;
use ricemath_fluid_fittings_capi as ffi;

fn clean_detail() -> ffi::RmFluidfittingsErrorDetail {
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

#[test]
fn given_valid_input_when_called_then_output_equals_core_result_and_detail_is_zero() {
    for input in [f64::MIN_POSITIVE, 10.0] {
        let mut out = -1.0_f64;
        let mut detail = clean_detail();
        // SAFETY: output and detail are separate, aligned writable values.
        let code = unsafe { ffi::rm_fluidfittings_cv_to_kv(input, &raw mut out, &raw mut detail) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            core_crate::valve::cv_to_kv(input).unwrap().to_bits()
        );
        assert_eq!((detail.code, detail.set), (0, 0));
        assert!(detail.field.iter().all(|c| *c == 0));
        assert!(detail.reason.iter().all(|c| *c == 0));
    }
}

#[test]
fn given_zero_input_when_called_then_code_is_257_and_output_is_unchanged() {
    let mut out = -7.0_f64;
    let mut detail = clean_detail();
    // SAFETY: output and detail are separate, aligned writable values.
    let code = unsafe { ffi::rm_fluidfittings_k_to_kv(0.0, 0.1, &raw mut out, &raw mut detail) };
    assert_eq!(code, 257);
    assert_eq!(ffi::rm_fluidfittings_error_kind(code), 1);
    assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
    assert_eq!(detail.code, 257);
}

#[test]
fn given_packed_codes_when_decoded_then_kind_names_are_exact() {
    for (kind, name) in [
        (1, "invalid_input"),
        (2, "no_value"),
        (3, "no_convergence"),
        (4, "null_pointer"),
        (5, "panic"),
        (6, "unknown_error"),
    ] {
        let code = 512 + kind;
        assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
        // SAFETY: the exported helper returns a static nul-terminated string.
        let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
        assert_eq!(actual.to_bytes(), name.as_bytes());
    }
}
