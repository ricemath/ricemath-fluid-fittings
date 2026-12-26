//! The measured `_u` and `_f32_u` exports: header coverage, plain result bits, atomic errors.

use ricemath_fluid_fittings_capi as ffi;
use ricemath_fluid_fittings_capi::measured::{Measured, MeasuredOut};
use std::{fs, path::PathBuf};

fn read(relative: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(path).unwrap_or_default()
}

/// Every export of `src/measured.rs` has both declarations in the optional header and none in
/// the plain header.
#[test]
fn header_covers_every_measured_export() {
    let source = read("src/measured.rs");
    let optional = read("include/ricemath_fluid_fittings_uncertain.h");
    let plain = read("include/ricemath_fluidfittings.h");
    let mut count = 0;
    for name in source
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| w.starts_with("rm_fluid_fittings_") && w.ends_with("_u"))
    {
        count += 1;
        let decl = format!("int32_t {name}(");
        assert!(optional.contains(&decl), "missing declaration of {name}");
        assert!(!plain.contains(name), "plain header names {name}");
    }
    // 33 functions, two precisions each, every name appears once in the list.
    assert_eq!(count, 66);
}

/// The plain header has no measured declaration (its numbers are unchanged).
#[test]
fn plain_header_has_no_measured_type() {
    let plain = read("include/ricemath_fluidfittings.h");
    assert!(!plain.contains("rm_measured"));
}

fn m(value: f64, std_dev: f64) -> Measured<f64> {
    Measured { value, std_dev }
}

fn out() -> MeasuredOut<f64> {
    MeasuredOut {
        value: 1.5,
        std_dev: 2.5,
        note: 77,
    }
}

#[test]
fn nominal_bits_equal_plain_call() {
    let mut o = out();
    let mut plain = 0.0_f64;
    // SAFETY: all pointers are valid for one value; detail is null (allowed).
    let s = unsafe {
        ffi::measured::rm_fluid_fittings_k_to_cv_u(
            m(2.0, 0.1),
            m(0.05, 0.001),
            &raw mut o,
            core::ptr::null_mut(),
        )
    };
    // SAFETY: as above.
    let p =
        unsafe { ffi::rm_fluidfittings_k_to_cv(2.0, 0.05, &raw mut plain, core::ptr::null_mut()) };
    assert_eq!((s, p), (0, 0));
    assert_eq!(o.value.to_bits(), plain.to_bits());
    assert!(o.std_dev > 0.0);
    assert_eq!(o.note, 0);
}

#[test]
fn bad_std_dev_names_the_field_and_leaves_output() {
    let mut o = out();
    let mut detail = ffi::RmFluidfittingsErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: all pointers are valid for one value.
    let s = unsafe {
        ffi::measured::rm_fluid_fittings_cv_to_k_u(
            m(10.0, -1.0),
            m(0.1, 0.0),
            &raw mut o,
            &raw mut detail,
        )
    };
    assert_eq!(s & 255, ffi::RM_FLUIDFITTINGS_INVALID_INPUT);
    assert_eq!(s >> 8, 1);
    let field: Vec<u8> = detail
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    assert_eq!(field, b"std_dev");
    assert_eq!((o.value, o.std_dev, o.note), (1.5, 2.5, 77));
}

#[test]
fn null_out_is_a_null_pointer_error() {
    // SAFETY: a null `out` and a null `detail` are allowed.
    let s = unsafe {
        ffi::measured::rm_fluid_fittings_cv_to_k_u(
            m(10.0, 0.1),
            m(0.1, 0.0),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s & 255, ffi::RM_FLUIDFITTINGS_NULL_POINTER);
}
