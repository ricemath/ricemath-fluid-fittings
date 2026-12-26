//! C caller checks that `call` forwards the core result and does not write a made-up
//! default value.
use ricemath_fluid_fittings::valve;
use ricemath_fluid_fittings_capi as ffi;

#[test]
fn forwards_nonzero_value() {
    // Given a valid Cv, when C calls the export, then the output is the core result.
    let cv = 12.5_f64;
    let want = valve::cv_to_k(cv, 0.1).expect("core accepts a positive Cv");
    assert_ne!(want.to_bits(), 0.0_f64.to_bits());
    let mut out = -7.0_f64;
    // SAFETY: out is an aligned writable value; a null detail is allowed.
    let code =
        unsafe { ffi::rm_fluidfittings_cv_to_k(cv, 0.1, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(out.to_bits(), want.to_bits());
}

#[test]
fn forwards_core_error() {
    // Given an invalid Cv, when C calls the export, then the code is the core error code
    // and the output is not written.
    let cv = -1.0_f64;
    let err = valve::cv_to_k(cv, 0.1).expect_err("core rejects a negative Cv");
    let want = ffi::error_code(&err, &["cv"]);
    assert_ne!(want, 0);
    let mut out = -7.0_f64;
    // SAFETY: out is an aligned writable value; a null detail is allowed.
    let code =
        unsafe { ffi::rm_fluidfittings_cv_to_k(cv, 0.1, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, want);
    assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
}
