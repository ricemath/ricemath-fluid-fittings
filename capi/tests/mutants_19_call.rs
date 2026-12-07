//! C caller checks that `call` forwards each core result of a typed export.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, basis, orifice};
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

/// The code, field and reason that C sees for a core result.
fn expected_fault<T>(
    result: &Result<T, Error>,
    names: &[&str],
) -> (i32, &'static str, &'static str) {
    match result {
        Ok(_) => (0, "", ""),
        Err(Error::InvalidInput { name, reason }) => {
            let position = names.iter().position(|n| n == name).unwrap();
            (
                1 + 256 * (i32::try_from(position).unwrap() + 1),
                name,
                reason,
            )
        }
        Err(Error::NoValue { reason }) => (2, "", reason),
        Err(Error::NoConvergence { reason }) => (3, "", reason),
        Err(_) => (6, "", ""),
    }
}

macro_rules! basis_calls {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            // Given ordinary, boundary and invalid inputs, when C calls
            // change_k_basis, then the export gives the core result.
            for (k1, d1, d2) in [
                (0.5, 0.1, 0.2),
                (2.0, 0.3, 0.1),
                (0.0, 0.1, 0.1),
                (<$t>::MIN_POSITIVE, 1.0, 1.0),
                (-1.0, 0.1, 0.2),
                (0.5, 0.0, 0.2),
                (0.5, 0.1, -0.2),
                (<$t>::NAN, 0.1, 0.2),
                (0.5, <$t>::INFINITY, 0.2),
            ] {
                let sentinel: $t = -7.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                let expected = basis::change_k_basis::<$t>(k1, d1, d2);
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(k1, d1, d2, &raw mut out, &raw mut detail) };
                let (expected_code, field, reason) = expected_fault(&expected, &["k1", "d1", "d2"]);
                match expected {
                    Ok(value) => assert_eq!(out.to_bits(), value.to_bits()),
                    Err(_) => assert_eq!(out.to_bits(), sentinel.to_bits()),
                }
                assert_eq!(code, expected_code);
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), expected_code & 255);
                check_detail(&detail, code, field, reason);
            }
            // A real value must differ from the default zero so a skipped
            // closure is seen.
            let mut out: $t = 0.0;
            // SAFETY: out is writable and null detail is supported.
            let code = unsafe { ffi::$export(0.5, 0.1, 0.2, &raw mut out, core::ptr::null_mut()) };
            assert_eq!(code, 0);
            assert!(out > 0.0);
        }
    };
}

basis_calls!(
    given_f64_basis_when_called_then_core_result_survives,
    f64,
    rm_fluidfittings_change_k_basis
);
basis_calls!(
    given_f32_basis_when_called_then_core_result_survives,
    f32,
    rm_fluidfittings_change_k_basis_f32
);

#[test]
fn given_taps_codes_when_orifice_coefficient_called_then_core_result_survives() {
    // Given every taps code and codes just outside the range, when C calls
    // the orifice coefficient, then the export gives the core result.
    let names = ["d", "d_o", "re_d", "taps"];
    for taps in [-1, 0, 1, 2, 3] {
        let expected = ffi::taps_of(taps)
            .and_then(|t| orifice::orifice_coefficient::<f64>(0.1, 0.05, 1.0e5, t));
        let mut out = -7.0_f64;
        let mut detail = dirty_detail();
        // SAFETY: out and detail are separate aligned writable values.
        let code = unsafe {
            ffi::rm_fluidfittings_orifice_coefficient(
                0.1,
                0.05,
                1.0e5,
                taps,
                &raw mut out,
                &raw mut detail,
            )
        };
        let (expected_code, field, reason) = expected_fault(&expected, &names);
        match expected {
            Ok(value) => {
                assert!(value > 0.0);
                assert_eq!(out.to_bits(), value.to_bits());
            }
            Err(_) => {
                assert_eq!(expected_code, 1 + 256 * 4);
                assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
            }
        }
        assert_eq!(code, expected_code);
        check_detail(&detail, code, field, reason);
    }

    // Given a null output, when called, then the null pointer code wins.
    let mut detail = dirty_detail();
    // SAFETY: null output is supported and detail is writable.
    let code = unsafe {
        ffi::rm_fluidfittings_orifice_coefficient(
            0.1,
            0.05,
            1.0e5,
            9,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(code, 4 + 256 * 5);
    check_detail(&detail, code, "out", "the pointer is null");
}

#[test]
fn given_every_kind_when_decoded_then_numeric_kind_and_exact_name_match() {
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
        for code in [kind, kind + 256, kind + 1280] {
            assert_eq!(ffi::rm_fluidfittings_error_kind(code), kind);
            // SAFETY: the export returns a static nul-terminated string.
            let actual = unsafe { CStr::from_ptr(ffi::rm_fluidfittings_error_kind_name(code)) };
            assert_eq!(actual.to_bytes(), name.as_bytes());
        }
    }
}

#[test]
fn given_text_at_capacity_when_detail_built_then_final_byte_is_nul() {
    // Given ASCII of exactly 31 bytes, 32 bytes and UTF-8 that crosses the
    // limit, when a fault builds a detail, then whole characters fit and
    // byte 31 stays nul.
    const EXACT: &str = "0123456789012345678901234567890";
    for name in [
        EXACT,
        "01234567890123456789012345678901",
        "0123456789012345678901234567890é",
    ] {
        let error = Error::InvalidInput { name, reason: name };
        let detail = ffi::fault_of(&error, &[name]).detail();
        check_detail(&detail, 257, EXACT, name);
    }
}
