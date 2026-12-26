//! C caller checks that the export forwards the core result, writes no made-up default,
//! and copies the error text with its final nul.
use ricemath_fluid_fittings::valve;
use ricemath_fluid_fittings_capi as ffi;

#[test]
fn value_is_core_result_not_default() {
    // Given a valid Cv, when C calls the export, then the output bits equal the core result.
    let cv = 3.25_f64;
    let want = valve::cv_to_k(cv, 0.1).expect("core accepts a positive Cv");
    let mut out = 0.0_f64;
    // SAFETY: out is an aligned writable value; a null detail is allowed.
    let code =
        unsafe { ffi::rm_fluidfittings_cv_to_k(cv, 0.1, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), want.to_bits());
    assert_ne!(out.to_bits(), 0);
}

#[test]
fn error_detail_text_is_terminated() {
    // Given an invalid Cv, when C calls the export, then code and field match the core.
    let err = valve::cv_to_k(-1.0, 0.1).expect_err("core rejects a negative Cv");
    let mut out = 0.0_f64;
    // SAFETY: a zeroed detail is a valid value of this plain C struct.
    let mut d: ffi::RmFluidfittingsErrorDetail = unsafe { core::mem::zeroed() };
    d.field = [1; 32];
    // SAFETY: out and detail are aligned and writable.
    let code = unsafe { ffi::rm_fluidfittings_cv_to_k(-1.0, 0.1, &raw mut out, &raw mut d) };
    assert_eq!(code, ffi::error_code(&err, &["cv"]));
    assert_eq!(d.code, code);
    assert_eq!(d.field[2], 0);
    assert_eq!(d.field[0].to_ne_bytes()[0], b'c');
    assert_eq!(d.field[1].to_ne_bytes()[0], b'v');
}
