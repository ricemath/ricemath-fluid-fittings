//! C caller checks that `call` forwards each core result of the pressure-drop and
//! sharp-entrance exports, and does not write a made-up default value.

use core::ffi::{CStr, c_char};
use ricemath_fluid_fittings::{Error, basis, entrance};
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

macro_rules! three_arg_calls {
    ($test:ident, $t:ty, $core:path, $export:ident, $names:expr) => {
        #[test]
        fn $test() {
            // Given ordinary, boundary and invalid inputs, when C calls the export,
            // then it gives the code, detail and output bits of the core result.
            let mut nonzero_ok = 0;
            for (a, b, c) in [
                (0.5, 1000.0, 2.0),
                (1.5, 1.2, 10.0),
                (0.0, 1000.0, 2.0),
                (<$t>::MIN_POSITIVE, 1.0, 1.0),
                (0.5, 1000.0, 0.0),
                (-1.0, 1000.0, 2.0),
                (0.5, 0.0, 2.0),
                (0.5, -1.0, 2.0),
                (<$t>::NAN, 1000.0, 2.0),
                (0.5, <$t>::INFINITY, 2.0),
                (0.5, 1000.0, <$t>::NAN),
            ] {
                let sentinel: $t = -7.0;
                let mut out = sentinel;
                let mut detail = dirty_detail();
                let expected = $core(a, b, c);
                // SAFETY: out and detail are separate aligned writable values.
                let code = unsafe { ffi::$export(a, b, c, &raw mut out, &raw mut detail) };
                let (want, field, reason) = expected_fault(&expected, &$names);
                assert_eq!(code, want, "inputs {a} {b} {c}");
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
                        assert_eq!(out.to_bits(), sentinel.to_bits());
                        assert_ne!(kind_name(code), "ok");
                    }
                }
            }
            assert!(nonzero_ok >= 2, "a default zero output must not pass");
        }
    };
}

three_arg_calls!(
    pressure_drop_f64_forwards_core,
    f64,
    basis::pressure_drop::<f64>,
    rm_fluidfittings_pressure_drop,
    ["k", "rho", "v"]
);
three_arg_calls!(
    pressure_drop_f32_forwards_core,
    f32,
    basis::pressure_drop::<f32>,
    rm_fluidfittings_pressure_drop_f32,
    ["k", "rho", "v"]
);
three_arg_calls!(
    k_from_pressure_drop_f64_forwards_core,
    f64,
    basis::k_from_pressure_drop::<f64>,
    rm_fluidfittings_k_from_pressure_drop,
    ["dp", "rho", "v"]
);
three_arg_calls!(
    k_from_pressure_drop_f32_forwards_core,
    f32,
    basis::k_from_pressure_drop::<f32>,
    rm_fluidfittings_k_from_pressure_drop_f32,
    ["dp", "rho", "v"]
);

#[test]
fn entrance_sharp_forwards_core_constant() {
    // Given no argument, when C calls entrance_sharp, then the output is the core
    // constant, not a default zero, and the detail is all zero.
    let mut out = -7.0_f64;
    let mut detail = dirty_detail();
    // SAFETY: out and detail are separate aligned writable values.
    let code = unsafe { ffi::rm_fluidfittings_entrance_sharp(&raw mut out, &raw mut detail) };
    assert_eq!(code, ffi::RM_FLUIDFITTINGS_OK);
    assert_eq!(out.to_bits(), entrance::entrance_sharp::<f64>().to_bits());
    assert_ne!(out, 0.0);
    check_detail(&detail, 0, "", "");

    let mut out32 = -7.0_f32;
    let mut detail32 = dirty_detail();
    // SAFETY: out32 and detail32 are separate aligned writable values.
    let code32 =
        unsafe { ffi::rm_fluidfittings_entrance_sharp_f32(&raw mut out32, &raw mut detail32) };
    assert_eq!(code32, ffi::RM_FLUIDFITTINGS_OK);
    assert_eq!(out32.to_bits(), entrance::entrance_sharp::<f32>().to_bits());
    check_detail(&detail32, 0, "", "");
}

#[test]
fn null_out_is_reported_before_the_core_call() {
    // Given a null out pointer, when C calls a three-argument export, then the code
    // is null_pointer at position 3 (4 + 256 * 4) and the detail names `out`.
    let mut detail = dirty_detail();
    // SAFETY: a null out is allowed by the contract; detail is aligned and writable.
    let code = unsafe {
        ffi::rm_fluidfittings_pressure_drop(
            0.5,
            1000.0,
            2.0,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(code, 4 + 256 * 4);
    assert_eq!(
        ffi::rm_fluidfittings_error_kind(code),
        ffi::RM_FLUIDFITTINGS_NULL_POINTER
    );
    assert_eq!(kind_name(code), "null_pointer");
    check_detail(&detail, code, "out", "the pointer is null");
}
