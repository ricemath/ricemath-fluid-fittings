//! Edge cases of the `_f32`, `_ratio` and `_i64` forms, and the coverage of docs/number-forms.tsv.
use core::ptr::null_mut;
use ricemath_fluid_fittings_capi as c;

const INVALID_AT_FIRST: i32 = c::RM_FLUIDFITTINGS_INVALID_INPUT + 256;

fn ratio(num: i64, den: i64) -> c::RmRatio {
    c::RmRatio { num, den }
}

fn expansion_i64(d1: i64, d2: i64) -> (i32, f64) {
    let mut out = 0.0_f64;
    let pointer = &raw mut out;
    // SAFETY: `pointer` is a live local and `detail` is null.
    let code = unsafe { c::rm_fluidfittings_expansion_sudden_i64(d1, d2, pointer, null_mut()) };
    (code, out)
}

fn expansion_ratio(d1: c::RmRatio, d2: c::RmRatio) -> i32 {
    let mut out = 0.0_f64;
    let pointer = &raw mut out;
    // SAFETY: `pointer` is a live local and `detail` is null.
    unsafe { c::rm_fluidfittings_expansion_sudden_ratio(d1, d2, pointer, null_mut()) }
}

#[test]
fn integer_above_two_pow_53_is_an_error() {
    assert_eq!(
        expansion_i64((1 << 53) + 1, (1 << 54) + 2).0,
        INVALID_AT_FIRST
    );
    assert_eq!(expansion_i64(1, 2).0, 0);
    assert_eq!(
        expansion_ratio(ratio((1 << 53) + 1, 1), ratio(1, 1)),
        INVALID_AT_FIRST
    );
}

#[test]
fn two_pow_53_is_exact() {
    assert_eq!(expansion_i64(1 << 53, 1 << 53), (0, 0.0));
}

#[test]
fn denominator_zero_is_an_error() {
    let code = expansion_ratio(ratio(1, 2), ratio(1, 0));
    assert_eq!(code, c::RM_FLUIDFITTINGS_INVALID_INPUT + 256 * 2);
}

#[test]
fn value_above_the_f32_range_is_an_error() {
    let mut out = 0.0_f32;
    let pointer = &raw mut out;
    // 1e20 fits in `f32`, the result 0.5e40 does not.
    // SAFETY: `pointer` is a live local and `detail` is null.
    let code =
        unsafe { c::rm_fluidfittings_pressure_drop_f32(1.0, 1.0, 1e20, pointer, null_mut()) };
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
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_fluidfittings.h")).unwrap();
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
