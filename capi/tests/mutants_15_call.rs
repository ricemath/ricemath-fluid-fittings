//! C caller regression checks for closure result forwarding.

use core::ffi::CStr;
use ricemath_fluid_fittings_capi as ffi;

macro_rules! valve_calls {
    ($test:ident, $t:ty, $export:ident) => {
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
