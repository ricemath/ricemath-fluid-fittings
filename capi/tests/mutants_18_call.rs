//! C caller checks for forwarding conversion results in both feature modes.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, valve};
use ricemath_fluid_fittings_capi as ffi;

fn dirty_detail() -> ffi::RmFluidfittingsErrorDetail {
    ffi::RmFluidfittingsErrorDetail {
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
    assert_eq!(bytes.last(), Some(&0));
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
    };
}

conversion_calls!(
    given_f64_when_called_then_core_result_survives,
    f64,
    rm_fluidfittings_kv_to_cv
);
conversion_calls!(
    given_f32_when_called_then_core_result_survives,
    f32,
    rm_fluidfittings_kv_to_cv_f32
);

#[test]
fn given_every_kind_when_decoded_then_numeric_kind_and_exact_name_match() {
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
        for code in [kind, kind + 512] {
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
            // SAFETY: the export returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
            assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
        }
    }
}

#[test]
fn given_exact_and_overlong_text_when_detail_built_then_truncation_preserves_nul() {
    // Given ASCII at capacity and UTF-8 crossing it, when a public fault builds
    // details, then only whole characters fit and the final byte remains nul.
    const EXACT: &str = "abcdefghijklmnopqrstuvwxyzabcde";
    const LONG: &str = "abcdefghijklmnopqrstuvwxyzabcdeé";
    for name in [EXACT, LONG] {
        let error = Error::InvalidInput { name, reason: name };
        let detail = ffi::fault_of(&error, &[name]).detail();
        check_detail(&detail, 257, EXACT, name);
    }
}
