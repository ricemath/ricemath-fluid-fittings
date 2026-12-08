//! C caller checks that `call` forwards each core result of exports that earlier rows
//! did not test (curved diffuser, beveled contraction, quarter-circle orifice), and does
//! not write a made-up default value.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, contraction, diffuser, orifice};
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

fn kind_name(code: i32) -> String {
    let name = ffi::rm_fluidfittings_error_kind_name(code);
    // SAFETY: the export returns a pointer to a static nul-terminated string.
    unsafe { CStr::from_ptr(name) }
        .to_string_lossy()
        .into_owned()
}

/// The code, field and reason that C sees for a core result.
fn expected_fault<T>(
    result: &Result<T, Error>,
    names: &[&str],
) -> (i32, &'static str, &'static str) {
    match result {
        Ok(_) => (0, "", ""),
        Err(Error::InvalidInput { name, reason }) => {
            let position: i32 = (1..)
                .zip(names)
                .find_map(|(i, n)| (n == name).then_some(i))
                .unwrap_or(0);
            (1 + 256 * position, name, reason)
        }
        Err(Error::NoValue { reason }) => (2, "", reason),
        Err(Error::NoConvergence { reason }) => (3, "", reason),
        Err(_) => (6, "", ""),
    }
}

macro_rules! forwards {
    ($test:ident, $t:ty, $core:path, $export:ident, $names:expr, ($($v:ident),+), [$($case:expr),+ $(,)?]) => {
        #[test]
        fn $test() {
            // Given ordinary, boundary and invalid inputs, when C calls the export,
            // then it gives the code, detail and output bits of the core result.
            let mut nonzero_ok = 0;
            let mut errors = 0;
            let cases = [$($case),+];
            for ($($v,)+) in cases {
                let sentinel: $t = -7.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                let expected = $core($($v),+);
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { ffi::$export($($v,)+ &raw mut out, &raw mut detail) };
                let (want, field, reason) = expected_fault(&expected, &$names);
                assert_eq!(code, want, "inputs {:?}", ($($v,)+));
                assert_eq!(ffi::rm_fluidfittings_error_kind(code), want & 255);
                check_detail(&detail, want, field, reason);
                match expected {
                    Ok(v) => {
                        assert_eq!(out.to_bits(), v.to_bits());
                        assert_eq!(kind_name(code), "ok");
                        if v != 0.0 {
                            nonzero_ok += 1;
                        }
                    }
                    Err(_) => {
                        errors += 1;
                        assert_eq!(out.to_bits(), sentinel.to_bits());
                        assert_eq!(kind_name(code), "invalid_input");
                    }
                }
            }
            assert!(nonzero_ok >= 2, "a default zero output must not pass");
            assert!(errors >= 2, "each test must also forward a core error");
        }
    };
}

macro_rules! diffuser_curved_cases {
    ($test:ident, $t:ident, $export:ident) => {
        forwards!(
            $test,
            $t,
            diffuser::diffuser_curved::<$t>,
            $export,
            ["d1", "d2", "l"],
            (a, b, c),
            [
                (0.1, 0.2, 0.3),
                (0.05, 0.3, 0.01),
                (0.1, 0.2, 0.0),
                (0.1, 0.1, 0.3),
                (0.2, 0.1, 0.3),
                (0.0, 0.2, 0.3),
                (0.1, 0.2, -1.0),
                ($t::NAN, 0.2, 0.3),
                (0.1, $t::INFINITY, 0.3),
                (0.1, 0.2, $t::NAN),
            ]
        );
    };
}

macro_rules! contraction_beveled_cases {
    ($test:ident, $t:ident, $export:ident) => {
        forwards!(
            $test,
            $t,
            contraction::contraction_beveled::<$t>,
            $export,
            ["d1", "d2", "l", "angle"],
            (a, b, c, e),
            [
                (0.2, 0.1, 0.02, 45.0),
                (0.3, 0.1, 0.05, 120.0),
                (0.2, 0.1, 0.0, 0.0),
                (0.2, 0.1, 0.02, 180.0),
                (0.1, 0.2, 0.02, 45.0),
                (0.2, 0.0, 0.02, 45.0),
                (0.2, 0.1, -1.0, 45.0),
                (0.2, 0.1, 0.02, -1.0),
                (0.2, 0.1, 0.02, $t::NAN),
                ($t::INFINITY, 0.1, 0.02, 45.0),
            ]
        );
    };
}

macro_rules! quarter_circle_cases {
    ($test:ident, $t:ident, $export:ident) => {
        forwards!(
            $test,
            $t,
            orifice::orifice_quarter_circle_coefficient::<$t>,
            $export,
            ["d", "d_o"],
            (a, b),
            [
                (0.1, 0.05),
                (0.2, 0.08),
                (0.1, 0.03),
                (0.1, 0.1),
                (0.1, 0.2),
                (0.0, 0.05),
                (0.1, 0.0),
                (-0.1, 0.05),
                ($t::NAN, 0.05),
                (0.1, $t::INFINITY),
            ]
        );
    };
}

diffuser_curved_cases!(
    diffuser_curved_f64_forwards_core,
    f64,
    rm_fluidfittings_diffuser_curved
);
diffuser_curved_cases!(
    diffuser_curved_f32_forwards_core,
    f32,
    rm_fluidfittings_diffuser_curved_f32
);
contraction_beveled_cases!(
    contraction_beveled_f64_forwards_core,
    f64,
    rm_fluidfittings_contraction_beveled
);
contraction_beveled_cases!(
    contraction_beveled_f32_forwards_core,
    f32,
    rm_fluidfittings_contraction_beveled_f32
);
quarter_circle_cases!(
    quarter_circle_f64_forwards_core,
    f64,
    rm_fluidfittings_orifice_quarter_circle_coefficient
);
quarter_circle_cases!(
    quarter_circle_f32_forwards_core,
    f32,
    rm_fluidfittings_orifice_quarter_circle_coefficient_f32
);

#[test]
fn null_out_is_reported_before_the_core_call() {
    // Given a null out pointer, when C calls a four-argument export, then the code
    // is null_pointer at position 4 (4 + 256 * 5) and the detail names `out`.
    let mut detail = dirty_detail();
    // SAFETY: a null out is allowed by the contract; detail is aligned and writable.
    let code = unsafe {
        ffi::rm_fluidfittings_contraction_beveled(
            0.2,
            0.1,
            0.02,
            45.0,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(code, 4 + 256 * 5);
    assert_eq!(
        ffi::rm_fluidfittings_error_kind(code),
        ffi::RM_FLUIDFITTINGS_NULL_POINTER
    );
    assert_eq!(kind_name(code), "null_pointer");
    check_detail(&detail, code, "out", "the pointer is null");
}
