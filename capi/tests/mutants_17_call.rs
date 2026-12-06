//! C caller checks for forwarding expansion results and errors through `call`.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, expansion};
use ricemath_fluid_fittings_capi as ffi;

fn dirty_detail() -> ffi::RmFluidfittingsErrorDetail {
    ffi::RmFluidfittingsErrorDetail {
        code: -1,
        set: u32::MAX,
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
    assert_eq!(bytes.last(), Some(&0));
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
            // Given unequal, equal and invalid diameters, when C calls the
            // expansion export, then the core result or exact error survives.
            for (d1, d2) in [
                (0.05, 0.1),
                (0.1, 0.1),
                (0.0, 0.1),
                (0.1, 0.0),
                (0.2, 0.1),
                (<$t>::NAN, 0.1),
                (0.1, <$t>::INFINITY),
            ] {
                let sentinel: $t = -7.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                let expected = expansion::expansion_sudden::<$t>(d1, d2);
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(d1, d2, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = match expected {
                    Ok(value) => {
                        assert_eq!(out.to_bits(), value.to_bits());
                        Some((0, "", ""))
                    }
                    Err(Error::InvalidInput { name, reason }) => {
                        assert_eq!(out.to_bits(), sentinel.to_bits());
                        let position = ["d1", "d2"].iter().position(|n| *n == name).unwrap();
                        Some((
                            1 + 256 * (i32::try_from(position).unwrap() + 1),
                            name,
                            reason,
                        ))
                    }
                    Err(_) => None,
                }
                .unwrap();
                assert_eq!(code, expected_code);
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), expected_code & 255);
                check_detail(&detail, code, field, reason);
            }

            // Given null output and invalid diameters, when called, then null wins.
            let mut detail = dirty_detail();
            // SAFETY: null output is supported and detail is writable.
            let code = unsafe { ffi::$export(0.0, 0.0, core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, 772);
            check_detail(&detail, code, "out", "the pointer is null");

            // Given null detail, when called successfully, then output is written.
            let mut out: $t = -7.0;
            // SAFETY: out is writable and null detail is supported.
            let code = unsafe { ffi::$export(0.05, 0.1, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert_eq!(
                out.to_bits(),
                expansion::expansion_sudden::<$t>(0.05, 0.1)
                    .unwrap()
                    .to_bits()
            );
        }
    };
}

expansion_calls!(
    given_f64_diameters_when_called_then_core_result_is_forwarded,
    f64,
    rm_fluidfittings_expansion_sudden
);
expansion_calls!(
    given_f32_diameters_when_called_then_core_result_is_forwarded,
    f32,
    rm_fluidfittings_expansion_sudden_f32
);

#[test]
fn given_each_kind_when_decoded_then_exact_kind_and_name_are_returned() {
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
        for code in [kind, kind + 768] {
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
            // SAFETY: the export returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
            assert_eq!(actual.to_bytes_with_nul().last(), Some(&0));
        }
    }
}
