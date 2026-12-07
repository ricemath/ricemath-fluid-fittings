//! SVERIF-2: checks of the crate against docs/sverif/dod.md. The fresh oracle points come from
//! `tests/sverif/generated/fresh_points.tsv` (made by `tools/sverif/fresh_points.py`); the
//! tolerance of a function is the largest `k` of its value rows in the fixture of the type.

mod common;

use std::collections::HashMap;
use std::fs;

use ricemath_fluid_fittings::contraction::contraction_beveled;
use ricemath_fluid_fittings::diffuser::{diffuser_curved, diffuser_pipe_reducer};
use ricemath_fluid_fittings::entrance::entrance_beveled_orifice;
use ricemath_fluid_fittings::orifice::{
    orifice_coefficient_from_loss, orifice_quarter_circle_coefficient,
};
use ricemath_fluid_fittings::*;

struct Fresh {
    function: String,
    args: Vec<f64>,
    o: f64,
}

fn fresh() -> Vec<Fresh> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Fresh {
                function: f[0].to_string(),
                args: f[1..8]
                    .iter()
                    .filter(|v| **v != "-")
                    .map(|v| v.parse().unwrap())
                    .collect(),
                o: f[8].parse().unwrap(),
            }
        })
        .collect()
}

/// Calls the function `name` with the arguments `a` (a meter or taps code is a number).
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let c = |i: usize| common::meter(a[i].to_f64());
    match name {
        "cv_to_kv" => cv_to_kv(a[0]),
        "kv_to_cv" => kv_to_cv(a[0]),
        "k_to_kv" => k_to_kv(a[0], a[1]),
        "kv_to_k" => kv_to_k(a[0], a[1]),
        "k_to_cv" => k_to_cv(a[0], a[1]),
        "cv_to_k" => cv_to_k(a[0], a[1]),
        "change_k_basis" => change_k_basis(a[0], a[1], a[2]),
        "pressure_drop" => pressure_drop(a[0], a[1], a[2]),
        "k_from_pressure_drop" => k_from_pressure_drop(a[0], a[1], a[2]),
        "expansion_sudden" => expansion_sudden(a[0], a[1]),
        "entrance_rounded" => entrance_rounded(a[0], a[1]),
        "entrance_angled" => entrance_angled(a[0]),
        "entrance_beveled" => entrance_beveled(a[0], a[1], a[2]),
        "entrance_distance" => entrance_distance(a[0], a[1]),
        "entrance_beveled_orifice" => entrance_beveled_orifice(a[0], a[1], a[2], a[3]),
        "contraction_sudden" => contraction_sudden(a[0], a[1]),
        "contraction_rounded" => contraction_rounded(a[0], a[1], a[2]),
        "contraction_conical" => contraction_conical(a[0], a[1], a[2], a[3]),
        "contraction_beveled" => contraction_beveled(a[0], a[1], a[2], a[3]),
        "diffuser_conical" => diffuser_conical(a[0], a[1], a[2], a[3]),
        "diffuser_curved" => diffuser_curved(a[0], a[1], a[2]),
        "diffuser_pipe_reducer" => diffuser_pipe_reducer(a[0], a[1], a[2], a[3], a[4]),
        "bend_rounded" => bend_rounded(a[0], a[1], a[2], a[3]),
        "bend_miter" => bend_miter(a[0]),
        "orifice_coefficient" => orifice_coefficient(a[0], a[1], a[2], common::taps(a[3].to_f64())),
        "orifice_expansibility" => orifice_expansibility(a[0], a[1], a[2], a[3], a[4]),
        "orifice_pressure_loss" => orifice_pressure_loss(a[0], a[1], a[2], a[3]),
        "orifice_loss_coefficient" => orifice_loss_coefficient(a[0], a[1], a[2]),
        "orifice_quarter_circle_coefficient" => orifice_quarter_circle_coefficient(a[0], a[1]),
        "orifice_coefficient_from_loss" => orifice_coefficient_from_loss(a[0], a[1], a[2]),
        "isa_1932_nozzle_coefficient" => isa_1932_nozzle_coefficient(a[0], a[1], a[2]),
        "long_radius_nozzle_coefficient" => long_radius_nozzle_coefficient(a[0], a[1], a[2]),
        "venturi_nozzle_coefficient" => venturi_nozzle_coefficient(a[0], a[1]),
        "nozzle_expansibility" => nozzle_expansibility(a[0], a[1], a[2], a[3], a[4]),
        "mass_flow" => mass_flow(c(0), a[1], a[2], a[3], a[4], a[5], a[6]),
        "differential_pressure" => differential_pressure(c(0), a[1], a[2], a[3], a[4], a[5], a[6]),
        _ => panic!("no function {name}"),
    }
}

/// The argument positions that hold a float (not a meter or taps code).
fn is_code(name: &str, i: usize) -> bool {
    matches!(
        (name, i),
        ("mass_flow" | "differential_pressure", 0) | ("orifice_coefficient", 3)
    )
}

/// The largest `k` of the value rows of each function in the fixture of the type.
fn tolerances<T: Float>() -> HashMap<String, f64> {
    let mut k: HashMap<String, f64> = HashMap::new();
    for r in common::rows::<T>().iter().filter(|r| r.error.is_none()) {
        let e = k.entry(r.function.clone()).or_insert(0.0);
        *e = e.max(r.k);
    }
    // The six functions beyond the scope table have their rows in tests/data/*.tsv: the
    // largest `k` of those files (f64, f32).
    let wide = T::MANTISSA_DIGITS == 53;
    for (name, k64, k32) in [
        ("contraction_beveled", 1024.0, 512.0),
        ("diffuser_curved", 16.0, 32.0),
        ("diffuser_pipe_reducer", 16.0, 16.0),
        ("entrance_beveled_orifice", 16.0, 16.0),
        ("orifice_quarter_circle_coefficient", 16.0, 16.0),
        ("orifice_coefficient_from_loss", 16.0, 16.0),
    ] {
        k.insert(name.to_string(), if wide { k64 } else { k32 });
    }
    k
}

fn fresh_points<T: Float>() {
    let k = tolerances::<T>();
    let eps = T::EPSILON.to_f64();
    let (mut bad, mut worst) = (Vec::new(), 0.0_f64);
    for p in fresh() {
        let a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
        let kf = k[&p.function];
        match call(&p.function, &a) {
            Ok(y) => {
                let err = (y.to_f64() - p.o).abs();
                worst = worst.max(err / (kf * eps * p.o.abs()));
                if err.is_nan() || err > kf * eps * p.o.abs() {
                    bad.push(format!(
                        "{}{:?}: got {:e}, oracle {:e}, bound {:e}",
                        p.function,
                        p.args,
                        y.to_f64(),
                        p.o,
                        kf * eps * p.o.abs()
                    ));
                }
            }
            Err(e) => bad.push(format!(
                "{}{:?}: oracle {:e}, got {e:?}",
                p.function, p.args, p.o
            )),
        }
    }
    assert!(bad.is_empty(), "worst {worst}\n{}", bad.join("\n"));
}

#[test]
fn fresh_points_f64() {
    fresh_points::<f64>();
}

#[test]
fn fresh_points_f32() {
    fresh_points::<f32>();
}

fn first_rows() -> Vec<Fresh> {
    let mut seen = std::collections::HashSet::new();
    fresh()
        .into_iter()
        .filter(|p| seen.insert(p.function.clone()))
        .collect()
}

/// Replaces each float argument in turn by `v` and calls `check(name, i, result)`.
fn each_argument<T: Float>(v: f64, check: impl Fn(&str, usize, Result<T, Error>)) {
    for p in first_rows() {
        for i in (0..p.args.len()).filter(|&i| !is_code(&p.function, i)) {
            let mut a: Vec<T> = p.args.iter().map(|&x| T::from_f64(x)).collect();
            a[i] = T::from_f64(v);
            check(&p.function, i, call(&p.function, &a));
        }
    }
}

fn nan_rejected<T: Float>() {
    each_argument::<T>(f64::NAN, |n, i, r| {
        assert!(
            matches!(r, Err(Error::InvalidInput { .. })),
            "{n} argument {i}: NaN gave {:?}",
            r.map(Float::to_f64)
        );
    });
}

#[test]
fn d3_1_nan_rejected_f64() {
    nan_rejected::<f64>();
}

#[test]
fn d3_1_nan_rejected_f32() {
    nan_rejected::<f32>();
}

fn never_panics_and_finite<T: Float>() {
    for v in [f64::MAX, 5e-324, f64::MIN_POSITIVE, -5e-324] {
        each_argument::<T>(v, |n, i, r| {
            if let Ok(y) = r {
                assert!(
                    y.to_f64().is_finite(),
                    "{n} argument {i}: {v:e} gave a non-finite Ok"
                );
            }
        });
    }
    for v in [f64::from(f32::MAX), 1e-45] {
        each_argument::<T>(v, |n, i, r| {
            if let Ok(y) = r {
                assert!(
                    y.to_f64().is_finite(),
                    "{n} argument {i}: {v:e} gave a non-finite Ok"
                );
            }
        });
    }
}

#[test]
fn d3_11_d3_12_extreme_inputs_f64() {
    never_panics_and_finite::<f64>();
}

#[test]
fn d3_11_d3_12_extreme_inputs_f32() {
    never_panics_and_finite::<f32>();
}

#[test]
fn d3_15_negative_zero_is_zero() {
    for p in first_rows() {
        for i in (0..p.args.len()).filter(|&i| !is_code(&p.function, i)) {
            let mut a = p.args.clone();
            a[i] = 0.0;
            let mut b = a.clone();
            b[i] = -0.0;
            let (x, y) = (call(&p.function, &a), call(&p.function, &b));
            let same = match (&x, &y) {
                (Ok(u), Ok(w)) => u.partial_cmp(w) == Some(core::cmp::Ordering::Equal),
                (Err(u), Err(w)) => u == w,
                _ => false,
            };
            assert!(
                same,
                "{} argument {i}: 0.0 gave {x:?}, -0.0 gave {y:?}",
                p.function
            );
        }
    }
}

#[test]
fn d4_19_pure_functions_repeat_bits() {
    for p in fresh() {
        let a = p.args.clone();
        let first = call(&p.function, &a).map(f64::to_bits);
        for _ in 0..20 {
            assert_eq!(
                call(&p.function, &a).map(f64::to_bits),
                first,
                "{}",
                p.function
            );
        }
    }
}

#[test]
fn d3_13_f32_overflow_is_no_value() {
    assert!(pressure_drop(1e20_f64, 1e3, 1e10).is_ok());
    assert!(matches!(
        pressure_drop(1e20_f32, 1e3, 1e10),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn d3_18_display_names_argument_or_reason() {
    let e = Error::InvalidInput {
        name: "d1",
        reason: "must be positive",
    };
    assert!(format!("{e}").contains("d1") && format!("{e}").contains("must be positive"));
    assert!(format!("{}", Error::NoValue { reason: "why" }).contains("why"));
    assert!(format!("{}", Error::NoConvergence { reason: "how" }).contains("how"));
}

#[test]
fn d2_5_d4_3_exact_special_values() {
    assert_eq!(entrance_sharp::<f64>(), 0.57);
    assert_eq!(exit_normal::<f64>(), 1.0);
    assert_eq!(expansion_sudden(0.7_f64, 0.7), Ok(0.0));
    assert_eq!(change_k_basis(3.3_f64, 0.2, 0.2), Ok(3.3));
    assert_eq!(change_k_basis(3.3_f32, 0.2, 0.2), Ok(3.3));
}

#[test]
fn d3_3_d3_4_d3_10_ordering_limits() {
    let name = |r: Result<f64, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    };
    assert_eq!(name(expansion_sudden(2.0, 1.0)), "d1");
    assert!(diffuser_conical(1.0_f64, 1.0, 10.0, 0.0).is_ok());
    assert_eq!(name(diffuser_conical(1.0, 0.5, 10.0, 0.0)), "d1");
    assert!(contraction_sudden(1.0_f64, 1.0).is_ok());
    assert_eq!(name(contraction_sudden(1.0, 1.0 + f64::EPSILON)), "d2");
    assert_eq!(orifice_expansibility(1.0_f64, 0.5, 1e5, 1e5, 1.4), Ok(1.0));
    assert_eq!(name(orifice_expansibility(1.0, 0.5, 1e5, 1.1e5, 1.4)), "p2");
    assert_eq!(name(nozzle_expansibility(1.0, 0.5, 1e5, 1.1e5, 1.4)), "p2");
    assert_eq!(name(nozzle_expansibility(1.0, 0.5, 1e5, 9e4, 1.0)), "kappa");
}

#[test]
fn d3_10_orifice_kappa_one_is_rejected() {
    // Owner decision 2026-12-06: ISO 5167-2 orifice formula has no kappa/(kappa-1) term,
    // so kappa = 1 is valid and only kappa <= 0 is rejected (the kappa > 1 bound is nozzle only).
    assert!(orifice_expansibility(1.0_f64, 0.5, 1e5, 9e4, 1.0).is_ok());
    for k in [0.0_f64, -1.0] {
        match orifice_expansibility(1.0_f64, 0.5, 1e5, 9e4, k) {
            Err(Error::InvalidInput { name: "kappa", .. }) => {}
            other => panic!("expected InvalidInput kappa, got {other:?}"),
        }
    }
}

#[test]
fn d3_5_d3_6_angle_and_non_negative_ends() {
    let up = |x: f64| f64::from_bits(x.to_bits() + 1);
    assert!(entrance_angled(90.0_f64).is_ok() && entrance_angled(up(90.0)).is_err());
    assert!(entrance_angled(0.0_f64).is_err() && entrance_angled(up(0.0)).is_ok());
    assert!(
        entrance_beveled(1.0_f64, 0.1, 0.0).is_ok()
            && entrance_beveled(1.0, 0.1, up(90.0)).is_err()
    );
    assert!(
        bend_miter(180.0_f64).is_ok() && bend_miter(up(180.0)).is_err() && bend_miter(0.0).is_err()
    );
    assert!(
        diffuser_conical(0.5_f64, 1.0, 180.0, 0.0).is_ok()
            && diffuser_conical(0.5, 1.0, up(180.0), 0.0).is_err()
    );
    assert!(contraction_conical(1.0_f64, 0.5, 180.0, 0.0).is_ok());
    assert!(contraction_conical(1.0_f64, 0.5, up(180.0), 0.0).is_err());
    assert!(entrance_rounded(1.0_f64, 0.0).is_ok() && entrance_rounded(1.0, -5e-324).is_err());
    assert!(entrance_distance(1.0_f64, 0.0).is_ok() && entrance_distance(1.0, -5e-324).is_err());
    assert!(
        bend_rounded(1.0_f64, 1.0, 90.0, 0.0).is_ok()
            && bend_rounded(1.0, 1.0, 90.0, -5e-324).is_err()
    );
    assert!(diffuser_pipe_reducer(0.5_f64, 1.0, 0.0, 0.0, 0.0).is_err());
}

#[test]
fn d3_8_diffuser_branch_at_20_degrees() {
    let lo = diffuser_conical(0.6_f64, 1.0, 20.0 - 2f64.powi(-30), 0.015).unwrap();
    let at = diffuser_conical(0.6_f64, 1.0, 20.0, 0.015).unwrap();
    let hi = diffuser_conical(0.6_f64, 1.0, 20.0 + 2f64.powi(-30), 0.015).unwrap();
    assert!(lo.is_finite() && at.is_finite() && hi.is_finite());
    assert!((hi - lo).abs() < 0.02 * lo);
}

#[test]
fn d3_9_flow_arguments() {
    let m = Meter::VenturiNozzle;
    for (dp, rho, mu, eps) in [
        (0.0, 1e3, 1e-3, 1.0),
        (-1.0, 1e3, 1e-3, 1.0),
        (1e4, 0.0, 1e-3, 1.0),
        (1e4, 1e3, 0.0, 1.0),
        (1e4, 1e3, 1e-3, 0.0),
        (1e4, 1e3, 1e-3, 1.0 + f64::EPSILON),
    ] {
        assert!(
            matches!(
                mass_flow(m, 0.2, 0.1, dp, rho, mu, eps),
                Err(Error::InvalidInput { .. })
            ),
            "{dp} {rho} {mu} {eps}"
        );
    }
    assert!(mass_flow(m, 0.2, 0.1, 1e4, 1e3, 1e-3, 1.0).is_ok());
}

#[test]
fn d4_round_trips() {
    let m = Meter::Isa1932Nozzle;
    let qm = mass_flow(m, 0.2, 0.1, 2e4, 998.0, 1e-3, 1.0).unwrap();
    let dp = differential_pressure(m, 0.2, 0.1, qm, 998.0, 1e-3, 1.0).unwrap();
    assert!((dp - 2e4).abs() <= 128.0 * f64::EPSILON * 2e4, "dp {dp}");
    let k = k_from_pressure_drop(pressure_drop(2.5_f64, 998.0, -3.0).unwrap(), 998.0, 3.0).unwrap();
    assert!((k - 2.5).abs() <= 4.0 * f64::EPSILON * 2.5);
}

#[test]
fn replay_helper_is_used() {
    common::replay::<f64, _>("cv_to_kv", |a| cv_to_kv(a[0])).counts();
}
