//! Regression coverage for forwarding closure results through the C boundary.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings as core_crate;
use ricemath_fluid_fittings_capi as ffi;

fn dirty_detail() -> ffi::RmFluidfittingsErrorDetail {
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

fn check_text(actual: &[c_char], expected: &str) {
    let bytes: Vec<_> = actual.iter().map(|c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.get(..expected.len()), Some(expected.as_bytes()));
    assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
    assert_eq!(actual.last(), Some(&0));
}

fn check_detail(detail: &ffi::RmFluidfittingsErrorDetail, code: i32, field: &str, reason: &str) {
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
    assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
    check_text(&detail.field, field);
    check_text(&detail.reason, reason);
}

macro_rules! expansion_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given valid and boundary diameters, when C calls the wrapper,
            // then it forwards the core result or leaves output intact on error.
            let mut out: $t = -7.0;
            let mut detail = dirty_detail();
            for (d1, d2) in [(0.05, 0.1), (0.1, 0.1), (0.0, 0.1), (0.1, 0.0)] {
                let before = out.to_bits();
                let expected = core_crate::expansion::expansion_sudden(d1, d2);
                // SAFETY: output and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(d1, d2, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = match expected {
                    Ok(value) => {
                        assert_eq!(out.to_bits(), value.to_bits());
                        Some((0, "", ""))
                    }
                    Err(core_crate::Error::InvalidInput { name, reason }) => {
                        assert_eq!(out.to_bits(), before);
                        let expected_code = match name {
                            "d1" => Some(257),
                            "d2" => Some(513),
                            _ => None,
                        }
                        .unwrap();
                        Some((expected_code, name, reason))
                    }
                    Err(_) => None,
                }
                .unwrap();
                assert_eq!(code, expected_code);
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
                check_detail(&detail, code, field, reason);
            }
            // Given a null output and invalid inputs, when called, then the
            // pointer check takes priority over calling the core closure.
            // SAFETY: null output is supported and detail is writable.
            let code = unsafe { ffi::$export(0.0, 0.0, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 772);
            check_detail(&detail, code, "out", "the pointer is null");
            // Given null detail, when called, then the result still reaches C.
            // SAFETY: output is writable and null detail is supported.
            let code = unsafe { ffi::$export(0.05, 0.1, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                out.to_bits(),
                core_crate::expansion::expansion_sudden::<$t>(0.05, 0.1)
                    .unwrap()
                    .to_bits()
            );
        }
    };
}

expansion_calls!(
    given_f64_boundaries_when_called_then_core_result_reaches_c,
    f64,
    rm_fluidfittings_expansion_sudden
);
expansion_calls!(
    given_f32_boundaries_when_called_then_core_result_reaches_c,
    f32,
    rm_fluidfittings_expansion_sudden_f32
);

#[test]
fn given_packed_codes_when_decoded_then_kind_and_name_are_exact() {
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
        let code = 768 + kind;
        assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
        // SAFETY: the export returns a static nul-terminated string.
        let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
        assert_eq!(actual.to_bytes(), name.as_bytes());
        assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
    }
}
