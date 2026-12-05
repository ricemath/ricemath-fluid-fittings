//! Exported call regression tests, also runnable without the C API's std feature.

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

macro_rules! conversion_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given boundary inputs and dirty detail, when the export runs,
            // then it forwards core results and preserves output on errors.
            let mut out: $t = -7.0;
            let mut detail = dirty_detail();
            for (kv, d) in [
                (2.0, 0.1),
                (0.0, 0.1),
                (2.0, 0.0),
                (-1.0, 0.0),
                (<$t>::NAN, 0.1),
                (2.0, <$t>::INFINITY),
                (<$t>::MIN_POSITIVE, <$t>::MAX),
                (4.0, 0.2),
            ] {
                let expected = core_crate::valve::kv_to_k(kv, d);
                let before = out.to_bits();
                // SAFETY: output and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(kv, d, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = match expected {
                    Ok(value) => {
                        assert_eq!(out.to_bits(), value.to_bits());
                        Some((0, "", ""))
                    }
                    Err(core_crate::Error::InvalidInput { name, reason }) => {
                        assert_eq!(out.to_bits(), before);
                        let expected_code = match name {
                            "kv" => Some(257),
                            "d" => Some(513),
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
            // Given invalid input and null output, when called, then the null
            // pointer at argument two wins over the invalid core argument.
            // SAFETY: null output is supported; detail is aligned and writable.
            let code = unsafe { ffi::$export(0.0, 0.0, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 772);
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), 4);
            check_detail(&detail, code, "out", "the pointer is null");
            // Given null detail, when called successfully, then output still
            // receives the core result bits.
            // SAFETY: output is aligned and writable; null detail is supported.
            let code = unsafe { ffi::$export(2.0, 0.1, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                out.to_bits(),
                core_crate::valve::kv_to_k::<$t>(2.0, 0.1)
                    .unwrap()
                    .to_bits()
            );
        }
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
