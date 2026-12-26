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
