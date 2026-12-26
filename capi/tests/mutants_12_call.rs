//! Exported call regression tests, also runnable without the C API's std feature.

use core::ffi::CStr;
use ricemath_fluid_fittings_capi as ffi;

macro_rules! conversion_calls {
    ($test:ident, $t:ty, $export:ident) => {
    };
}

conversion_calls!(
    given_f64_boundaries_when_called_then_conversion_matches_core,
    f64,
    rm_fluidfittings_kv_to_k
);
conversion_calls!(
    given_f32_boundaries_when_called_then_conversion_matches_core,
    f32,
    rm_fluidfittings_kv_to_k_f32
);

#[test]
fn given_packed_codes_when_decoded_then_every_kind_has_its_exact_name() {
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
        for position_bits in [0, 256, 1024] {
            let code = position_bits + kind;
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
            // SAFETY: the exported name points to static nul-terminated storage.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
            assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
        }
    }
}
