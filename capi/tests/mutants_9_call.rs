//! Observable C-call behavior with and without the `std` feature.

use core::ffi::CStr;
use ricemath_fluid_fittings_capi as ffi;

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
