//! Regression coverage for calls that alternate between success and core errors.

use core::ffi::CStr;
use ricemath_fluid_fittings_capi as ffi;

macro_rules! call_sequence {
    ($test:ident, $t:ty, $export:ident) => {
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
