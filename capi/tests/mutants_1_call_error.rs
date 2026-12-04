//! Tests that kill the mutants of the error-kind helpers and the version string.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings_capi as capi;

#[test]
fn kind_is_the_low_byte_for_every_kind() {
    for kind in 0..=7_i32 {
        assert_eq!(capi::rm_fluidfittings_error_kind(kind), kind);
        // A code with a position keeps the kind in its low byte.
        for pos in [1_i32, 2, 7] {
            assert_eq!(capi::rm_fluidfittings_error_kind(kind + 256 * pos), kind);
        }
    }
    assert_eq!(capi::rm_fluidfittings_error_kind(255), 255);
    assert_eq!(capi::rm_fluidfittings_error_kind(256), 0);
}

fn name_of(code: i32) -> String {
    let p = capi::rm_fluidfittings_error_kind_name(code);
    // SAFETY: the function returns a pointer to a static nul-terminated string.
    unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_owned()
}

#[test]
fn kind_name_is_exact_for_every_kind() {
    let names = [
        "ok",
        "invalid_input",
        "no_value",
        "no_convergence",
        "null_pointer",
        "panic",
        "unknown_error",
        "unknown",
    ];
    for (kind, want) in names.iter().enumerate() {
        let k = i32::try_from(kind).unwrap();
        assert_eq!(name_of(k), *want);
        assert_eq!(name_of(k + 256 * 3), *want);
    }
    assert_eq!(name_of(255), "unknown");
}

#[test]
fn error_code_of_a_failed_call_has_the_exact_kind() {
    let mut out = 0.0_f64;
    let mut d = core::mem::MaybeUninit::<capi::RmFluidfittingsErrorDetail>::uninit();
    // SAFETY: `out` and `d` are valid for one write each.
    let code = unsafe { capi::rm_fluidfittings_cv_to_kv(-1.0, &mut out, d.as_mut_ptr()) };
    assert_eq!(code, 1 + 256);
    assert_eq!(capi::rm_fluidfittings_error_kind(code), 1);
    assert_eq!(name_of(code), "invalid_input");
}

#[test]
fn version_string_is_nul_terminated() {
    let p = capi::rm_fluidfittings_version();
    let want = ricemath_fluid_fittings::VERSION;
    // SAFETY: the pointer is a static string; the byte after the text is read to check the nul.
    let (text, last) = unsafe {
        let s = core::slice::from_raw_parts(p.cast::<u8>(), want.len());
        (s.to_vec(), *p.add(want.len()))
    };
    assert_eq!(text, want.as_bytes());
    assert_eq!(last, 0 as c_char);
    // SAFETY: the string is nul-terminated, as checked above.
    let c = unsafe { CStr::from_ptr(p) };
    assert_eq!(c.to_bytes(), want.as_bytes());
}
