//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use common::{Row, rows};
use ricemath_fluid_fittings::Float;

const PLAN: [&str; 32] = [
    "bend_miter",
    "bend_rounded",
    "change_k_basis",
    "contraction_conical",
    "contraction_rounded",
    "contraction_sudden",
    "cv_to_k",
    "cv_to_kv",
    "differential_pressure",
    "diffuser_conical",
    "entrance_angled",
    "entrance_beveled",
    "entrance_distance",
    "entrance_rounded",
    "entrance_sharp",
    "exit_normal",
    "expansion_sudden",
    "isa_1932_nozzle_coefficient",
    "k_from_pressure_drop",
    "k_to_cv",
    "k_to_kv",
    "kv_to_cv",
    "kv_to_k",
    "long_radius_nozzle_coefficient",
    "mass_flow",
    "nozzle_expansibility",
    "orifice_coefficient",
    "orifice_expansibility",
    "orifice_loss_coefficient",
    "orifice_pressure_loss",
    "pressure_drop",
    "venturi_nozzle_coefficient",
];

fn names<T: Float>() -> Vec<String> {
    let mut v: Vec<String> = rows::<T>().into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    assert_eq!(names::<f64>(), PLAN, "values.tsv");
    assert_eq!(names::<f32>(), PLAN, "values_f32.tsv");
}

fn check_bounds(all: &[Row]) {
    for r in all {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert_eq!(r.scale.to_bits(), r.o.abs().to_bits(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            let e = r.error.as_deref().unwrap_or("");
            assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
        }
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    check_bounds(&rows::<f64>());
    check_bounds(&rows::<f32>());
}

/// Exact equality of two numbers (by their bits).
fn eq(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

fn has(all: &[Row], function: &str, test: impl Fn(&[f64]) -> bool) -> bool {
    all.iter()
        .any(|r| r.function == function && r.error.is_none() && test(&r.args))
}

/// The hard cases of `PLAN.md` have value rows: diameter ratios within `2^-20` of 1 (and
/// `2^-40` in the f64 file), where `K` goes to 0; a pressure ratio of `1 - 1e-10` in the
/// expansibility of a nozzle; a Reynolds number far below the stated range of the orifice;
/// the switch angles of the diffuser and the switch ratios of the entrances.
#[test]
fn the_hard_cases_have_rows() {
    let f64_rows = rows::<f64>();
    let f32_rows = rows::<f32>();
    let near = |e: f64| move |a: &[f64]| eq((a[1] - a[0]) / a[1], e);
    for all in [&f64_rows, &f32_rows] {
        assert!(has(all, "expansion_sudden", near(libm::ldexp(1.0, -20))));
        assert!(has(all, "diffuser_conical", |a| eq(
            1.0 - a[0],
            libm::ldexp(1.0, -20)
        )));
        assert!(has(all, "contraction_sudden", |a| eq(
            (a[0] - a[1]) / a[0],
            libm::ldexp(1.0, -20)
        )));
        assert!(has(all, "orifice_coefficient", |a| a[2] <= 100.0));
        for angle in [20.0, 60.0, 61.0] {
            assert!(has(all, "diffuser_conical", |a| eq(a[2], angle)));
        }
        assert!(has(all, "entrance_distance", |a| a[1] / a[0] > 0.05));
        assert!(has(all, "entrance_rounded", |a| a[1] > a[0]));
        assert!(has(all, "mass_flow", |a| eq(a[0], 5.0)));
    }
    assert!(has(
        &f64_rows,
        "expansion_sudden",
        near(libm::ldexp(1.0, -40))
    ));
    assert!(has(&f64_rows, "nozzle_expansibility", |a| (a[2] - a[3])
        / a[2]
        < 1e-9));
}

/// The rows of the trivial exit are exact: the replay of the oracle itself passes (this also
/// keeps every helper of `tests/common/` in use in this test file).
#[test]
fn the_exit_row_replays() {
    let r = common::replay::<f64, _>("exit_normal", |_| Ok(1.0));
    assert_eq!(r.counts(), (1, 0, 1));
}
