//! C-call regression tests for zero velocity, invalid density and overflow.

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

macro_rules! pressure_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given reused output and detail, when boundary and error inputs are
            // called, then C results match the core and errors preserve output.
            let mut out: $t = -7.0;
            let mut detail = dirty_detail();
            for (k, rho, velocity) in [
                (1.0, 1.0, -0.0),
                (1.0, 1.0, 2.0),
                (1.0, 0.0, 2.0),
                (1.0, 1.0, 0.0),
                (<$t>::MAX, <$t>::MAX, 2.0),
                (1.0, 1.0, <$t>::NAN),
                (1.0, 1.0, -2.0),
            ] {
                let expected = core_crate::basis::pressure_drop(k, rho, velocity);
                let before = out.to_bits();
                // SAFETY: output and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(k, rho, velocity, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = match expected {
                    Ok(value) => {
                        assert_eq!(out.to_bits(), value.to_bits());
                        Some((0, "", ""))
                    }
                    Err(core_crate::Error::InvalidInput { name, reason }) => {
                        assert_eq!(out.to_bits(), before);
                        let expected_code = match name {
                            "rho" => Some(513),
                            "v" => Some(769),
                            _ => None,
                        }
                        .unwrap();
                        Some((expected_code, name, reason))
                    }
                    Err(core_crate::Error::NoValue { reason }) => {
                        assert_eq!(out.to_bits(), before);
                        Some((2, "", reason))
                    }
                    Err(_) => None,
                }
                .unwrap();
                assert_eq!(code, expected_code);
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), expected_code & 255);
                check_detail(&detail, expected_code, field, reason);
            }
            // Given null output and invalid density, when called, then the null
            // pointer at C argument position three takes priority over the core.
            // SAFETY: null output is supported; detail is aligned and writable.
            let code = unsafe {
                // SAFETY: null output is supported; detail is aligned and writable.
                ffi::$export(1.0, 0.0, 2.0, core::ptr::null_mut(), &raw mut detail)
            };
            assert_eq!(code, 1028);
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), 4);
            check_detail(&detail, code, "out", "the pointer is null");
            // Given null detail, when a valid call runs, then the output still
            // receives the exact core result.
            // SAFETY: output is aligned and writable; null detail is supported.
            let code = unsafe { ffi::$export(1.0, 1.0, 2.0, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                out.to_bits(),
                core_crate::basis::pressure_drop::<$t>(1.0, 1.0, 2.0)
                    .unwrap()
                    .to_bits()
            );
        }
    };
}

pressure_calls!(
    given_f64_boundaries_when_called_then_pressure_matches_core,
    f64,
    rm_fluidfittings_pressure_drop
);
pressure_calls!(
    given_f32_boundaries_when_called_then_pressure_matches_core,
    f32,
    rm_fluidfittings_pressure_drop_f32
);

#[test]
fn given_all_kinds_when_packed_then_exported_decoders_return_exact_names() {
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
        let code = 1024 + kind;
        assert_eq!(ffi::rm_fluidfittings_error_kind(code), code & 255);
        // SAFETY: the exported name points to static nul-terminated storage.
        let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
        assert_eq!(actual.to_bytes(), name.as_bytes());
        assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
    }
}
