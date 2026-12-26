//! Regression coverage for the call helper in both feature modes.

use core::ffi::CStr;
use ricemath_fluid_fittings_capi as ffi;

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
