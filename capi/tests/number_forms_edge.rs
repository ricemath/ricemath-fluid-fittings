//! Edge cases of the `_f32`, `_ratio` and `_i64` forms, and the coverage of docs/number-forms.tsv.
use core::ptr::null_mut;
use ricemath_fluid_fittings_capi as c;

const INVALID_AT_FIRST: i32 = c::RM_FLUIDFITTINGS_INVALID_INPUT + 256;

fn ratio(num: i64, den: i64) -> c::RmRatio {
    c::RmRatio { num, den }
}

#[test]
fn integer_above_two_pow_53_is_an_error() {
    let mut out = 0.0_f64;
    // SAFETY: `out` is a live local and `detail` is null.
    let (odd, even, exact) = unsafe {
        (
            c::rm_fluidfittings_expansion_sudden_i64((1 << 53) + 1, (1 << 54) + 2, &mut out, null_mut()),
            c::rm_fluidfittings_expansion_sudden_i64(1, 2, &mut out, null_mut()),
            c::rm_fluidfittings_expansion_sudden_ratio(ratio((1 << 53) + 1, 1), ratio(1, 1), &mut out, null_mut()),
        )
    };
    assert_eq!(odd, INVALID_AT_FIRST);
    assert_eq!(even, 0);
    assert_eq!(exact, INVALID_AT_FIRST);
}

#[test]
fn two_pow_53_is_exact() {
    let mut out = 0.0_f64;
    // SAFETY: `out` is a live local and `detail` is null.
    let code = unsafe { c::rm_fluidfittings_expansion_sudden_i64(1 << 53, 1 << 53, &mut out, null_mut()) };
    assert_eq!(code, 0);
    assert_eq!(out, 0.0);
}

#[test]
fn denominator_zero_is_an_error() {
    let mut out = 0.0_f64;
    // SAFETY: `out` is a live local and `detail` is null.
    let code = unsafe { c::rm_fluidfittings_expansion_sudden_ratio(ratio(1, 2), ratio(1, 0), &mut out, null_mut()) };
    assert_eq!(code, c::RM_FLUIDFITTINGS_INVALID_INPUT + 256 * 2);
}

#[test]
fn value_above_the_f32_range_is_an_error() {
    let mut out = 0.0_f32;
    // 1e20 fits in `f32`, the result 0.5e40 does not.
    // SAFETY: `out` is a live local and `detail` is null.
    let code = unsafe { c::rm_fluidfittings_pressure_drop_f32(1.0, 1.0, 1e20, &mut out, null_mut()) };
    assert_ne!(code, 0);
}

#[test]
fn null_out_is_reported() {
    // SAFETY: a null `out` is the case under test; `detail` is null.
    let code = unsafe { c::rm_fluidfittings_expansion_sudden_i64(1, 2, null_mut(), null_mut()) };
    assert_eq!(code & 255, c::RM_FLUIDFITTINGS_NULL_POINTER);
}

#[test]
fn each_form_of_the_list_is_in_the_header() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_fluidfittings.h")).unwrap();
    let list = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let mut checked = 0;
    for line in list.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let plain = format!("rm_fluidfittings_{}(", cells[1]);
        if !header.contains(&plain) {
            continue;
        }
        for (column, ending) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            let name = format!("rm_fluidfittings_{}{ending}(", cells[1]);
            assert_eq!(cells[column] != "-", header.contains(&name), "{name}");
            checked += 1;
        }
    }
    assert!(checked >= 100);
}
