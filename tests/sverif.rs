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
    let mut rows: Vec<Fresh> = text
        .lines()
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
        .collect();
    // Constants have no distinct inputs; evaluate their specified values three times.
    for _ in 0..3 {
        for (function, o) in [("entrance_sharp", 0.57), ("exit_normal", 1.0)] {
            rows.push(Fresh {
                function: function.into(),
                args: Vec::new(),
                o,
            });
        }
    }
    rows
}

/// Calls the function `name` with the arguments `a` (a meter or taps code is a number).
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let c = |i: usize| common::meter(a[i].to_f64());
    match name {
        "entrance_sharp" => Ok(entrance_sharp()),
        "exit_normal" => Ok(exit_normal()),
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
fn d3_10_orifice_kappa_one_is_accepted() {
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

// ---- SVERIF fix 2: the statements that report.md marked SKIPPED (F2) ----

fn is_input_error(r: &Result<f64, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

#[test]
fn d3_2_infinite_inputs_rejected_f64() {
    for v in [f64::INFINITY, f64::NEG_INFINITY] {
        each_argument::<f64>(v, |n, i, r| {
            assert!(is_input_error(&r), "{n} argument {i}: {v} gave {r:?}");
        });
    }
}

#[test]
fn d3_2_infinite_inputs_rejected_f32() {
    for v in [f64::INFINITY, f64::NEG_INFINITY] {
        each_argument::<f32>(v, |n, i, r| {
            assert!(
                matches!(r, Err(Error::InvalidInput { .. })),
                "{n} argument {i}: {v} gave {:?}",
                r.map(Float::to_f64)
            );
        });
    }
}

#[test]
fn d3_7_contraction_rounded_ratio_range_and_continuity() {
    assert!(contraction_rounded(1.0_f64, 0.5, 0.0).is_ok());
    assert!(contraction_rounded(1.0_f64, 0.5, 0.5).is_ok());
    assert!(is_input_error(&contraction_rounded(
        1.0_f64,
        0.5,
        0.5 + 0.5 * f64::EPSILON
    )));
    assert!(is_input_error(&contraction_rounded(1.0_f64, 0.5, -5e-324)));
    let below = contraction_rounded(1.0_f64, 0.5, 0.5 * (1.0 - 2f64.powi(-30))).unwrap();
    let at = contraction_rounded(1.0_f64, 0.5, 0.5).unwrap();
    assert!(
        (at - below).abs() <= 1e-6 * at,
        "at {at:e}, below {below:e}"
    );
}

/// The relative difference of the f32 and the f64 result is within the f32 tolerance.
fn same_in_both(name: &str, a: &[f64]) {
    let k = tolerances::<f32>()[name];
    let a32: Vec<f32> = a.iter().map(|&v| f32::from_f64(v)).collect();
    let a64: Vec<f64> = a32.iter().map(|&v| f64::from(v)).collect();
    let wide = call::<f64>(name, &a64).unwrap();
    let narrow = f64::from(call::<f32>(name, &a32).unwrap());
    let bound = k * f64::from(f32::EPSILON) * wide.abs();
    assert!(
        (narrow - wide).abs() <= bound,
        "{name}{a:?}: f32 {narrow:e}, f64 {wide:e}, bound {bound:e}"
    );
}

#[test]
fn d3_14_f32_and_f64_agree_near_beta_one() {
    let near = |e: i32| 1.0 - 2f64.powi(-e);
    for e in [8, 12, 16] {
        let b = near(e);
        same_in_both("expansion_sudden", &[b, 1.0]);
        same_in_both("contraction_sudden", &[1.0, b]);
    }
    same_in_both("contraction_rounded", &[1.0, near(10), 0.001]);
    same_in_both("contraction_conical", &[1.0, near(10), 30.0, 0.02]);
    same_in_both("diffuser_conical", &[near(10), 1.0, 10.0, 0.02]);
    same_in_both("diffuser_pipe_reducer", &[near(10), 1.0, 0.3, 0.02, 0.02]);
}

#[test]
fn d3_16_no_convergence_search() {
    let meters = [
        Meter::Orifice(Taps::Corner),
        Meter::Orifice(Taps::Flange),
        Meter::Orifice(Taps::DAndHalfD),
        Meter::Isa1932Nozzle,
        Meter::LongRadiusNozzle,
        Meter::VenturiNozzle,
    ];
    let mut found = 0;
    for m in meters {
        for mu in [1e-12, 1e-6, 1e-3, 1.0, 1e3, 1e8] {
            for dp in [1e-9, 1e-3, 1.0, 1e5, 1e12] {
                for d_o in [0.001, 0.05, 0.1, 0.19] {
                    if let Err(Error::NoConvergence { .. }) =
                        mass_flow(m, 0.2, d_o, dp, 998.0, mu, 1.0)
                    {
                        found += 1;
                    }
                }
            }
        }
    }
    // 164 of the 720 grid cases give NoConvergence: the variant is reachable.
    assert!(found > 0, "no NoConvergence case found");
}

fn rising(f: impl Fn(f64) -> f64, xs: &[f64]) -> bool {
    xs.windows(2).all(|w| f(w[1]) >= f(w[0]))
}

fn falling(f: impl Fn(f64) -> f64, xs: &[f64]) -> bool {
    xs.windows(2).all(|w| f(w[1]) <= f(w[0]))
}

const BETAS: [f64; 6] = [0.1, 0.3, 0.5, 0.7, 0.9, 0.99];

#[test]
fn d4_5_pressure_drop_even_in_v_linear_in_rho_and_k() {
    for (k, rho, v) in [(0.5, 998.0, 2.0), (3.0, 1.2, 40.0), (12.0, 800.0, 0.3)] {
        let p = pressure_drop(k, rho, v).unwrap();
        assert_eq!(pressure_drop(k, rho, -v).unwrap(), p);
        let tol = 8.0 * f64::EPSILON * p;
        assert!((pressure_drop(k, 2.0 * rho, v).unwrap() - 2.0 * p).abs() <= 2.0 * tol);
        assert!((pressure_drop(3.0 * k, rho, v).unwrap() - 3.0 * p).abs() <= 3.0 * tol);
    }
}

#[test]
fn d4_6_sudden_expansion_and_contraction_in_beta() {
    assert!(rising(
        |b| expansion_sudden(b, 1.0).unwrap(),
        &[0.99, 0.9, 0.7, 0.5, 0.3, 0.1]
    ));
    assert_eq!(expansion_sudden(1.0_f64, 1.0), Ok(0.0));
    assert_eq!(contraction_sudden(1.0_f64, 1.0), Ok(0.0));
    assert!(falling(
        |b| contraction_sudden(1.0, b).unwrap(),
        &[0.1, 0.5, 0.9, 0.99, 1.0]
    ));
    let k = contraction_sudden(1.0_f64, 1e-6).unwrap();
    assert!((k - 0.57).abs() < 1e-5, "k {k}");
}

#[test]
fn d4_7_bends() {
    let angles = [10.0, 30.0, 45.0, 90.0, 135.0, 180.0];
    assert!(rising(|a| bend_miter(a).unwrap(), &angles));
    assert!(rising(
        |a| bend_rounded(1.0, 0.7, a, 0.02).unwrap(),
        &angles
    ));
    let k90 = bend_miter(90.0_f64).unwrap();
    assert!(k90 > bend_miter(45.0_f64).unwrap() && k90 < bend_miter(180.0_f64).unwrap());
    let k0 = bend_rounded(1.0_f64, 0.7, 90.0, 0.0).unwrap();
    assert!(k0 > 0.0);
    assert!(rising(
        |f| bend_rounded(1.0, 0.7, 90.0, f).unwrap(),
        &[0.0, 0.01, 0.02, 0.05]
    ));
}

#[test]
fn d4_8_entrances() {
    assert!(falling(
        |r| entrance_rounded(1.0, r).unwrap(),
        &[0.0, 0.01, 0.05, 0.1, 0.2]
    ));
    // The doc says rc = 0 gives 0.5700 to four digits, not exactly 0.57.
    let k0 = entrance_rounded(1.0_f64, 0.0).unwrap();
    assert!(
        (k0 - 0.57).abs() < 1e-4 && k0.to_bits() != 0.57_f64.to_bits(),
        "{k0}"
    );
    assert!(falling(
        |l| entrance_beveled(1.0, l, 30.0).unwrap(),
        &[0.0, 0.05, 0.1, 0.3, 0.5]
    ));
    // F3: entrance_distance falls with t/d (1.12 at 0, 0.57 above 0.05); dod.md says it rises.
    assert!(falling(
        |t| entrance_distance(1.0, t).unwrap(),
        &[0.0, 0.01, 0.05, 0.2, 0.5]
    ));
    assert_eq!(entrance_distance(1.0_f64, 0.0), Ok(1.12));
}

#[test]
fn d4_9_contraction_monotone() {
    assert!(falling(
        |r| contraction_rounded(1.0, 0.5, r).unwrap(),
        &[0.0, 0.05, 0.1, 0.25, 0.5]
    ));
    // F3: at rc/d2 = 1 the rounded form is 0.0145 at beta 0.5 (module doc formula), not 0.
    let at_one = contraction_rounded(1.0_f64, 0.5, 0.5).unwrap();
    assert!((at_one - 0.014_530_087_5).abs() < 1e-9, "{at_one}");
    assert!(falling(
        |b| contraction_conical(1.0, b, 30.0, 0.02).unwrap(),
        &BETAS
    ));
    assert!(falling(
        |b| contraction_beveled(1.0, b, 0.1, 30.0).unwrap(),
        &BETAS
    ));
}

#[test]
fn d4_10_contraction_equal_diameters_give_zero() {
    assert_eq!(contraction_rounded(1.0_f64, 1.0, 0.1), Ok(0.0));
    assert_eq!(contraction_conical(1.0_f64, 1.0, 30.0, 0.02), Ok(0.0));
    // F3: the beveled form rejects d2 = d1 (InvalidInput d2) and does not give 0.
    assert!(matches!(
        contraction_beveled(1.0_f64, 1.0, 0.1, 30.0),
        Err(Error::InvalidInput { name: "d2", .. })
    ));
}

#[test]
fn d4_11_orifice_coefficient_falls_with_reynolds() {
    for beta in [0.2, 0.4, 0.6] {
        for taps in [Taps::Corner, Taps::Flange, Taps::DAndHalfD] {
            let res = [5e3, 1e4, 5e4, 1e5, 1e6, 1e7];
            assert!(
                falling(
                    |re| orifice_coefficient(0.2, 0.2 * beta, re, taps).unwrap(),
                    &res
                ),
                "beta {beta} {taps:?}"
            );
        }
    }
}

#[test]
fn d4_12_expansibility() {
    assert_eq!(orifice_expansibility(1.0_f64, 0.5, 1e5, 1e5, 1.4), Ok(1.0));
    assert_eq!(nozzle_expansibility(1.0_f64, 0.5, 1e5, 1e5, 1.4), Ok(1.0));
    let p2s = [1e5, 9.5e4, 9e4, 8e4, 7e4];
    assert!(falling(
        |p| orifice_expansibility(1.0, 0.5, 1e5, p, 1.4).unwrap(),
        &p2s
    ));
    assert!(falling(
        |p| nozzle_expansibility(1.0, 0.5, 1e5, p, 1.4).unwrap(),
        &p2s
    ));
}

#[test]
fn d4_13_pressure_loss_and_loss_coefficient() {
    for (beta, c) in [(0.2, 0.6), (0.5, 0.6), (0.7, 0.62), (0.3, 0.9)] {
        let loss = orifice_pressure_loss(1.0_f64, beta, c, 1e4).unwrap();
        assert!((0.0..=1e4).contains(&loss), "beta {beta}: {loss}");
    }
    assert_eq!(orifice_loss_coefficient(1.0_f64, 1.0, 1.0), Ok(0.0));
}

#[test]
fn d4_14_meter_round_trip() {
    let meters = [
        Meter::Orifice(Taps::Corner),
        Meter::Orifice(Taps::Flange),
        Meter::Orifice(Taps::DAndHalfD),
        Meter::Isa1932Nozzle,
        Meter::LongRadiusNozzle,
        Meter::VenturiNozzle,
    ];
    for m in meters {
        for dp in [2e3, 2e4, 1e5, 5e5] {
            let qm = mass_flow(m, 0.2, 0.1, dp, 998.0, 1e-3, 1.0).unwrap();
            let back = differential_pressure(m, 0.2, 0.1, qm, 998.0, 1e-3, 1.0).unwrap();
            assert!(
                (back - dp).abs() <= 1024.0 * f64::EPSILON * dp,
                "{m:?} {dp}: {back}"
            );
        }
    }
}

#[test]
fn d4_15_flow_monotone() {
    let m = Meter::VenturiNozzle;
    assert!(rising(
        |dp| mass_flow(m, 0.2, 0.1, dp, 998.0, 1e-3, 1.0).unwrap(),
        &[1e3, 1e4, 1e5, 1e6]
    ));
    assert!(rising(
        |r| mass_flow(m, 0.2, 0.1, 1e4, r, 1e-3, 1.0).unwrap(),
        &[1.0, 10.0, 998.0, 1e4]
    ));
    assert!(rising(
        |q| differential_pressure(m, 0.2, 0.1, q, 998.0, 1e-3, 1.0).unwrap(),
        &[0.1, 1.0, 10.0, 50.0]
    ));
}

#[test]
fn d4_16_series_expansion_contraction_basis_change() {
    let (d1, d2, rho, v) = (0.3_f64, 0.1_f64, 998.0, 2.5);
    let v_large = v * (d2 / d1).powi(2);
    for k_small in [
        contraction_sudden(d1, d2).unwrap(),
        expansion_sudden(d2, d1).unwrap(),
    ] {
        let k_large = change_k_basis(k_small, d2, d1).unwrap();
        let p_small = pressure_drop(k_small, rho, v).unwrap();
        let p_large = pressure_drop(k_large, rho, v_large).unwrap();
        assert!(
            (p_small - p_large).abs() <= 64.0 * f64::EPSILON * p_small,
            "{p_small} {p_large}"
        );
    }
}

#[test]
fn d4_17_orifice_coefficient_from_loss_inverts_loss_coefficient() {
    for (beta, c) in [(0.2, 0.6), (0.3, 0.61), (0.5, 0.62), (0.6, 0.65)] {
        let k = orifice_loss_coefficient(1.0_f64, beta, c).unwrap();
        let back = orifice_coefficient_from_loss(1.0_f64, beta, k).unwrap();
        assert!(
            (back - c).abs() <= 64.0 * f64::EPSILON * c,
            "beta {beta}: {back} vs {c}"
        );
    }
}

#[test]
fn d4_18_orifice_taps_differ_only_by_tap_term() {
    for beta in [0.2, 0.3, 0.5] {
        for re in [5e3, 1e5, 1e7] {
            let c = orifice_coefficient(1.0_f64, beta, re, Taps::Corner).unwrap();
            let f = orifice_coefficient(1.0_f64, beta, re, Taps::Flange).unwrap();
            let h = orifice_coefficient(1.0_f64, beta, re, Taps::DAndHalfD).unwrap();
            for x in [c, f, h] {
                assert!((0.55..0.65).contains(&x), "C {x}");
            }
            assert!(
                (c - f).abs() < 0.02 && (c - h).abs() < 0.02,
                "beta {beta} re {re}: {c} {f} {h}"
            );
        }
    }
}

// These tests express the unmet DOD statements; the passing tests above pin current behavior.
#[test]
#[ignore = "F3: D4.8 says entrance_distance rises, but its documented formula falls"]
fn f3_d4_8_distance_rises() {
    assert!(entrance_distance(1.0_f64, 0.01).unwrap() < entrance_distance(1.0_f64, 0.05).unwrap());
}

#[test]
#[ignore = "F3: D4.9 says rounded contraction is zero at rc/d2 = 1"]
fn f3_d4_9_rounded_endpoint_is_zero() {
    assert_eq!(contraction_rounded(1.0_f64, 0.5, 0.5), Ok(0.0));
}

#[test]
#[ignore = "F3: D4.10 says equal-diameter beveled contraction gives zero"]
fn f3_d4_10_beveled_equal_diameters_are_zero() {
    assert_eq!(contraction_beveled(1.0_f64, 1.0, 0.1, 30.0), Ok(0.0));
}

#[test]
#[ignore = "F4: D1.9 six public functions are absent from root re-exports"]
fn f4_d1_9_all_functions_are_reexported() {
    let source = include_str!("../src/lib.rs");
    let exports = source
        .split("pub use ")
        .skip(1)
        .map(|part| part.split(';').next().unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    for name in [
        "contraction_beveled",
        "diffuser_curved",
        "diffuser_pipe_reducer",
        "entrance_beveled_orifice",
        "orifice_quarter_circle_coefficient",
        "orifice_coefficient_from_loss",
    ] {
        assert!(exports.contains(name), "missing root export {name}");
    }
}

#[test]
fn d3_17_all_error_variants_are_reachable() {
    assert!(matches!(
        pressure_drop(f64::NAN, 1.0, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        pressure_drop(f64::MAX, f64::MAX, f64::MAX),
        Err(Error::NoValue { .. })
    ));
    d3_16_no_convergence_search();
}

#[test]
#[ignore = "F5: D6.4 route-X citations with read:none have a non-missing locator"]
fn f5_d6_4_unread_citations_have_missing_locators() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/spec");
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|extension| extension == "yaml")
        {
            let text = fs::read_to_string(&path).unwrap();
            let mut locator = "";
            for line in text.lines().map(str::trim) {
                if let Some(value) = line.strip_prefix("locator:") {
                    locator = value.trim().trim_matches('"');
                }
                if line == "read: none" {
                    assert_eq!(locator, "missing", "{}", path.display());
                }
            }
        }
    }
}

#[test]
fn recheck_report_and_followups_are_consistent() {
    let report = include_str!("../docs/sverif/report.md");
    for id in ["F1", "F2", "F3", "F4", "F5"] {
        let finding = report.split(&format!("### {id} ")).nth(1).unwrap();
        let heading = finding.lines().next().unwrap();
        assert!(
            heading.contains("OPEN") || heading.contains("CLOSED"),
            "{id}"
        );
    }
    for line in include_str!("sverif.rs").lines().map(str::trim) {
        if let Some(reason) = line.strip_prefix("#[ignore = \"") {
            let id = reason.split(':').next().unwrap();
            let finding = report.split(&format!("### {id} ")).nth(1).unwrap();
            assert!(finding.lines().next().unwrap().contains("OPEN"), "{id}");
        }
    }
    let last = report
        .lines()
        .last()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>();
    assert_eq!(last.len(), 4);
    assert_eq!(last[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&last[1]));
    assert_eq!(last[2].len(), 10);
    assert_eq!(last[3].len(), 40);
    let followups = include_str!("../docs/sverif/followups.md");
    if last[1] == "A" {
        assert_eq!(followups, "No follow-up rows: grade A.\n");
    } else {
        let blocks = followups.split("KEY_TAIL: ").skip(1).collect::<Vec<_>>();
        assert!((1..=6).contains(&blocks.len()));
        for block in blocks {
            assert!(block.starts_with("SVERIF-FIX-R2-"));
            assert!(block.contains("SIZE: m\nDEPENDS_ON: none"));
            assert!(block.contains("Files it may change:"));
            assert!(
                block.contains("Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.")
            );
        }
    }
}

#[test]
fn d5_fresh_inventory_has_three_evaluations_per_function() {
    let mut counts = std::collections::BTreeMap::new();
    for row in fresh() {
        *counts.entry(row.function).or_insert(0) += 1;
    }
    assert_eq!(
        counts.len(),
        38,
        "fresh binding matrix must include constants"
    );
    assert!(counts.values().all(|&n| n >= 3));
}

// Independent ABI inventory: names and argument order are part of the public contract.
const BINDINGS: &[(&str, &str)] = &[
    ("cv_to_kv", "cv"),
    ("kv_to_cv", "kv"),
    ("k_to_kv", "k d"),
    ("kv_to_k", "kv d"),
    ("k_to_cv", "k d"),
    ("cv_to_k", "cv d"),
    ("change_k_basis", "k1 d1 d2"),
    ("pressure_drop", "k rho v"),
    ("k_from_pressure_drop", "dp rho v"),
    ("expansion_sudden", "d1 d2"),
    ("entrance_sharp", ""),
    ("exit_normal", ""),
    ("entrance_rounded", "d rc"),
    ("entrance_angled", "angle"),
    ("entrance_beveled", "d l angle"),
    ("entrance_distance", "d t"),
    ("contraction_sudden", "d1 d2"),
    ("contraction_rounded", "d1 d2 rc"),
    ("contraction_conical", "d1 d2 angle fd"),
    ("diffuser_conical", "d1 d2 angle fd"),
    ("bend_rounded", "d rc angle fd"),
    ("bend_miter", "angle"),
    ("orifice_expansibility", "d d_o p1 p2 kappa"),
    ("orifice_pressure_loss", "d d_o c dp"),
    ("orifice_loss_coefficient", "d d_o c"),
    ("isa_1932_nozzle_coefficient", "d d_o re_d"),
    ("long_radius_nozzle_coefficient", "d d_o re_d"),
    ("venturi_nozzle_coefficient", "d d_o"),
    ("nozzle_expansibility", "d d_o p1 p2 kappa"),
    ("orifice_coefficient", "d d_o re_d taps"),
    ("mass_flow", "meter d d_o dp rho mu epsilon"),
    ("differential_pressure", "meter d d_o qm rho mu epsilon"),
    ("contraction_beveled", "d1 d2 l angle"),
    ("diffuser_curved", "d1 d2 l"),
    ("diffuser_pipe_reducer", "d1 d2 l fd1 fd2"),
    ("entrance_beveled_orifice", "d d_o l angle"),
    ("orifice_quarter_circle_coefficient", "d d_o"),
    ("orifice_coefficient_from_loss", "d d_o k"),
];

fn binding_input<T: Float>() -> String {
    use core::fmt::Write as _;
    let mut text = format!("VERSION\t{}\n", env!("CARGO_PKG_VERSION"));
    for &(name, args) in BINDINGS {
        writeln!(text, "API\t{name}\t{args}").unwrap();
    }
    for p in binding_points::<T>() {
        let a: Vec<T> = p.args.iter().copied().map(T::from_f64).collect();
        // Enum conversion happens at the boundary before calling the core.
        if p.args.iter().enumerate().any(|(i, v)| {
            is_code(&p.function, i)
                && (!v.is_finite()
                    || *v < 0.0
                    || *v
                        > if p.function == "orifice_coefficient" {
                            2.0
                        } else {
                            5.0
                        })
        }) {
            continue;
        }
        let (code, field, reason, bits) = match call(&p.function, &a) {
            Ok(v) => (0, "", "", format!("{:016x}", v.to_f64().to_bits())),
            Err(Error::InvalidInput { name, reason }) => {
                let names = BINDINGS.iter().find(|b| b.0 == p.function).unwrap().1;
                let pos = names.split_whitespace().position(|n| n == name).unwrap();
                (1 + 256 * (pos + 1), name, reason, "-".into())
            }
            Err(Error::NoValue { reason }) => (2, "", reason, "-".into()),
            Err(Error::NoConvergence { reason }) => (3, "", reason, "-".into()),
            other => panic!("unexpected core result {other:?}"),
        };
        let args = p
            .args
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        writeln!(
            text,
            "ROW\t{}\t{args}\t{code}\t{field}\t{reason}\t{bits}",
            p.function
        )
        .unwrap();
    }
    text
}

fn binding_process(program: &str, args: &[&str], input: &str) {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    assert!(
        child.wait().unwrap().success(),
        "{program} binding verification failed"
    );
}

#[test]
fn d5_runtime_binding_matrix() {
    // The gate enables this only after the release C/wasm artifacts are built.
    if std::env::var_os("SVERIF_BINDINGS").is_none() {
        return;
    }
    for precision in ["f64", "f32"] {
        let input = if precision == "f64" {
            binding_input::<f64>()
        } else {
            binding_input::<f32>()
        };
        binding_process("node", &["wasm/tests/sverif.mjs", precision], &input);
        binding_process("python3", &["-c", PYTHON_BINDINGS, precision], &input);
        go_bindings(precision);
    }
}

const PYTHON_BINDINGS: &str = r"
import ast, ctypes as c, importlib, pathlib, re, struct, sys
sys.path.insert(0, str(pathlib.Path('python').resolve()))
p = importlib.import_module('ricemath_fluid_fittings')
n = importlib.import_module('ricemath_fluid_fittings._native')
lines = [line.rstrip('\n').split('\t') for line in sys.stdin]
version = lines[0][1]
api = {r[1]: r[2].split() for r in lines if r[0] == 'API'}
precision = sys.argv[1]
suffix = '_f32' if precision == 'f32' else ''
scalar = c.c_float if suffix else c.c_double
bits = lambda v: struct.pack('>d', v).hex()
expected = {name + s for name in api for s in ('', '_f32')}
errors = {'FluidFittingsError', 'InvalidInputError', 'NoValueError', 'NoConvergenceError',
          'NullPointerError', 'PanicError', 'UnknownError', 'LibraryNotFoundError'}
assert len(p.__all__) == len(set(p.__all__))
assert set(p.__all__) == expected | errors | {'__version__'}
stub = pathlib.Path('python/ricemath_fluid_fittings/__init__.pyi').read_text()
assert set(re.findall(r'^def (\w+)\(', stub, re.M)) == expected
typed = set()
for item in ast.parse(stub).body:
    if isinstance(item, (ast.FunctionDef, ast.ClassDef)):
        typed.add(item.name)
    elif isinstance(item, ast.ImportFrom) and item.level:
        typed.update(alias.asname or alias.name for alias in item.names)
    elif isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name):
        typed.add(item.target.id)
assert typed == expected | errors | {'__version__', 'Detail'}, typed ^ (expected | errors | {'__version__', 'Detail'})
assert p.__version__ == version == n.LIB.rm_fluidfittings_version().decode()
header = pathlib.Path('capi/include/ricemath_fluidfittings.h').read_text()
assert set(re.findall(r'\b(rm_fluidfittings_\w+)\(', header)) == {
    'rm_fluidfittings_' + name for name in expected
} | {'rm_fluidfittings_version', 'rm_fluidfittings_error_kind', 'rm_fluidfittings_error_kind_name'}
seen = set()
for row in (r for r in lines if r[0] == 'ROW'):
    _, name, raw, code, field, reason, want = row
    args = [float(v) for v in raw.split(',')] if raw else []
    names = api[name]
    args = [int(v) if key in ('meter', 'taps') else v for key, v in zip(names, args)]
    code = int(code)
    f = getattr(n.LIB, 'rm_fluidfittings_' + name + suffix)
    out, detail = scalar(-12345), n.Detail()
    c.memset(c.byref(detail), 0x7f, c.sizeof(detail))
    status = f(*args, c.byref(out), c.byref(detail))
    assert status == code == detail.code, (name, raw, status, code)
    assert detail.field.decode() == field and detail.reason.decode() == reason
    assert (detail.set, detail.expected, detail.found, detail.index,
            detail.expected_value, detail.found_value) == (0, 0, 0, 0, 0, 0)
    assert bits(out.value) == (want if code == 0 else bits(-12345.0)), (name, raw)
    retry = scalar(-12345)
    assert f(*args, c.byref(retry), None) == code
    assert bits(retry.value) == bits(out.value)
    if code == 0:
        assert bytes(detail) == bytes(c.sizeof(detail))
        assert bits(getattr(p, name + suffix)(*args)) == want
    else:
        seen.add(code & 255)
        try:
            getattr(p, name + suffix)(*args)
        except p.FluidFittingsError as error:
            assert (error.status, error.name, error.reason) == (code, field, reason)
            assert error.kind_name == {1:'invalid_input', 2:'no_value', 3:'no_convergence'}[code & 255]
        else:
            raise AssertionError((name, 'missing Python exception'))
assert seen == {1, 2, 3}
for name, names in api.items():
    f = getattr(n.LIB, 'rm_fluidfittings_' + name + suffix)
    args = [0 if key in ('meter', 'taps') else 1 for key in names]
    detail = n.Detail()
    code = 4 + 256 * (len(names) + 1)
    assert f(*args, None, c.byref(detail)) == code
    assert detail.code == code and detail.field == b'out' and detail.reason == b'the pointer is null'
    assert f(*args, None, None) == code
    try:
        getattr(p, name + suffix)(*([1] * (len(names) + 1)))
    except TypeError:
        pass
    else:
        raise AssertionError((name, 'wrong length accepted'))
    for i, key in enumerate(names):
        if key not in ('meter', 'taps'): continue
        for bad in (-1, 3 if key == 'taps' else 6, 2147483647):
            invalid = args.copy()
            invalid[i] = bad
            out = scalar(-12345)
            status = f(*invalid, c.byref(out), c.byref(detail))
            assert status == 1 + 256 * (i + 1) and detail.field.decode() == key
            assert out.value == -12345
            try:
                getattr(p, name + suffix)(*invalid)
            except p.InvalidInputError as error:
                assert error.status == status and error.name == key
            else:
                raise AssertionError((name, 'invalid Python enum accepted'))
print('SVERIF C/Python', precision, 'inventory, boundaries, bits and three core errors passed')
";

fn go_name(name: &str) -> String {
    name.split('_')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .unwrap()
                .to_uppercase()
                .chain(chars)
                .collect::<String>()
        })
        .collect()
}

fn go_bindings(precision: &str) {
    use core::fmt::Write as _;
    let cgo = fs::read_to_string("go/cgo/fluidfittingscgo.go").unwrap();
    let ty = if precision == "f64" {
        "float64"
    } else {
        "float32"
    };
    let suffix = if precision == "f64" { "" } else { "F32" };
    let k = if precision == "f64" {
        tolerances::<f64>()
    } else {
        tolerances::<f32>()
    };
    let input = if precision == "f64" {
        binding_input::<f64>()
    } else {
        binding_input::<f32>()
    };
    let mut source = String::from(
        "package main\nimport (\"math\"; \"errors\"; p \"github.com/ricemath/ricemath-fluid-fittings-rust/go\"; c \"github.com/ricemath/ricemath-fluid-fittings-rust/go/cgo\")\nfunc check(y, want, bound float64, e error, kind int) { if kind == 0 { if e != nil || math.IsNaN(y) || math.Abs(y-want)>bound { panic(\"Go fresh value\") }; return }; targets:=[]error{nil,p.ErrInvalidInput,p.ErrNoValue,p.ErrNoConvergence}; if !errors.Is(e,targets[kind]) { panic(\"Go error kind\") }; switch kind { case 1: var v *p.InvalidInputError; if !errors.As(e,&v) { panic(\"Go error type\") }; case 2: var v *p.NoValueError; if !errors.As(e,&v) { panic(\"Go error type\") }; case 3: var v *p.NoConvergenceError; if !errors.As(e,&v) { panic(\"Go error type\") } } }\nfunc main(){ if p.Version != \"0.1.0\" { panic(\"Go version\") }; var y ",
    );
    writeln!(source, "{ty}; var e error").unwrap();
    let mut missing = std::collections::BTreeSet::new();
    for row in input.lines().filter(|l| l.starts_with("ROW\t")) {
        let f: Vec<_> = row.split('\t').collect();
        let name = f[1];
        let kind = f[3].parse::<usize>().unwrap() & 255;
        let names = BINDINGS.iter().find(|b| b.0 == name).unwrap().1;
        let args: Vec<f64> = if f[2].is_empty() {
            vec![]
        } else {
            f[2].split(',').map(|s| s.parse().unwrap()).collect()
        };
        let args = names.split_whitespace().zip(args).map(|(n, a)| {
            if n == "meter" { format!("[]p.Meter{{p.NewOrificeMeter(0),p.NewOrificeMeter(1),p.NewOrificeMeter(2),p.NewIsa1932NozzleMeter(),p.NewLongRadiusNozzleMeter(),p.NewVenturiNozzleMeter()}}[{a}]") }
            else if n == "taps" { format!("p.Taps({a})") }
            else { format!("{ty}(math.Float64frombits({}))", a.to_bits()) }
        }).collect::<Vec<_>>().join(",");
        let want = if kind == 0 {
            f64::from_bits(u64::from_str_radix(f[6], 16).unwrap())
        } else {
            0.0
        };
        let eps = if precision == "f64" {
            f64::EPSILON
        } else {
            f64::from(f32::EPSILON)
        };
        let bound = k[name] * eps * want.abs();
        for package in ["p", "c"] {
            let member = go_name(name);
            if package == "c" && !cgo.contains(&format!("func {member}{suffix}(")) {
                missing.insert(member);
                continue;
            }
            let function = if package == "p" {
                format!("p.{member}[{ty}]")
            } else {
                format!("c.{member}{suffix}")
            };
            if names.is_empty() {
                writeln!(source, "y={function}(); e=nil").unwrap();
            } else {
                writeln!(source, "y,e={function}({args})").unwrap();
            }
            if package == "c" && kind == 0 {
                writeln!(
                    source,
                    "if math.Float64bits(float64(y)) != {} {{ panic(\"cgo bits\") }}",
                    want.to_bits()
                )
                .unwrap();
            }
            let tolerance = if package == "c" { 0.0 } else { bound };
            writeln!(source, "check(float64(y),{want:?},{tolerance:?},e,{kind})").unwrap();
        }
    }
    missing_cgo_compile(precision, &missing);
    source.push_str("}\n");
    run_go(precision, &source);
}

fn run_go(precision: &str, source: &str) {
    let path = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sverif-{precision}.go"));
    fs::write(&path, source).unwrap();
    let status = std::process::Command::new("go")
        .current_dir("go")
        .args(["run", "-p=2"])
        .arg(path)
        .env("GOMAXPROCS", "2")
        .env("GOPROXY", "off")
        .status()
        .unwrap();
    assert!(status.success(), "Go binding matrix failed");
}

fn check_cgo_findings(missing: &std::collections::BTreeSet<String>) {
    assert_eq!(
        *missing,
        [
            "ContractionBeveled",
            "DiffuserCurved",
            "DiffuserPipeReducer",
            "EntranceBeveledOrifice",
            "OrificeCoefficientFromLoss",
            "OrificeQuarterCircleCoefficient"
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
        "F4 missing cgo API inventory changed"
    );
}

#[test]
fn d5_d6_binding_evidence_is_reproducible() {
    let report = fs::read_to_string("docs/sverif/report.md").unwrap();
    for id in (1..=20).map(|n| format!("D5.{n}")).chain(["D6.8".into()]) {
        assert!(
            report.lines().any(|l| l.starts_with(&format!("| {id} |"))),
            "missing individual evidence: {id}"
        );
    }
    for doc in [
        "c-api",
        "wasm",
        "go",
        "python",
        "perl",
        "matlab",
        "excel",
        "excel-xll",
    ] {
        let path = format!("docs/{doc}.md");
        let text = fs::read_to_string(&path).unwrap();
        let missing: Vec<_> = BINDINGS
            .iter()
            .filter_map(|&(name, _)| {
                let upper = go_name(name);
                let camel = format!("{}{}", upper[..1].to_lowercase(), &upper[1..]);
                (!text.contains(name) && !text.contains(&upper) && !text.contains(&camel))
                    .then_some(name)
            })
            .collect();
        let evidence = format!(
            "| {path} | {} | {} |",
            38 - missing.len(),
            missing.join(", ")
        );
        assert!(
            report.lines().any(|l| l == evidence),
            "D6.8 inventory drift: {evidence}"
        );
    }
    // Every calculation must have generated value rows in both precisions.
    for &(name, _) in BINDINGS {
        for suffix in ["", "_f32"] {
            let fixtures =
                fs::read_to_string(format!("tests/fixtures/values{suffix}.tsv")).unwrap();
            let mut data = fixtures;
            for entry in fs::read_dir("tests/data").unwrap() {
                let path = entry.unwrap().path();
                let filename = path.file_name().unwrap().to_str().unwrap();
                if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("tsv"))
                    && filename.ends_with("_f32.tsv") != suffix.is_empty()
                {
                    data.push_str(&fs::read_to_string(path).unwrap());
                }
            }
            assert!(
                data.lines().any(|l| l.starts_with(&format!("{name}\t"))),
                "no {name}{suffix} fixture coverage"
            );
        }
    }
}

fn binding_points<T: Float>() -> Vec<Fresh> {
    let mut points = fresh();
    // Exercise every floating input and every enum independently, using valid other inputs.
    for p in first_rows() {
        for i in 0..p.args.len() {
            for bad in [
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
                -1.0,
                0.0,
                2.0,
                90.0,
                180.0,
                181.0,
            ] {
                let mut args = p.args.clone();
                args[i] = bad;
                points.push(Fresh {
                    function: p.function.clone(),
                    args,
                    o: 0.0,
                });
            }
        }
    }
    points.push(Fresh {
        function: "pressure_drop".into(),
        args: vec![
            if T::MANTISSA_DIGITS == 53 {
                f64::MAX
            } else {
                f64::from(f32::MAX)
            };
            3
        ],
        o: 0.0,
    });
    // Search separately for each precision; no assumed convergence behavior.
    let mut convergence = None;
    for mu in [1e-12, 1e-6, 1e-3, 1.0, 1e3, 1e8] {
        for dp in [1e-9, 1e-3, 1.0, 1e5, 1e12] {
            let args = vec![0.0, 0.2, 0.05, dp, 998.0, mu, 1.0];
            let typed: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            if matches!(call("mass_flow", &typed), Err(Error::NoConvergence { .. })) {
                convergence = Some(Fresh {
                    function: "mass_flow".into(),
                    args,
                    o: 0.0,
                });
            }
        }
    }
    points.push(convergence.unwrap());
    points
}

fn missing_cgo_compile(precision: &str, missing: &std::collections::BTreeSet<String>) {
    use core::fmt::Write as _;
    check_cgo_findings(missing);
    let suffix = if precision == "f64" { "" } else { "F32" };
    let mut source = String::from(
        "package main\nimport c \"github.com/ricemath/ricemath-fluid-fittings-rust/go/cgo\"\nfunc main(){\n",
    );
    for name in missing {
        writeln!(source, "_ = c.{name}{suffix}").unwrap();
    }
    source.push_str("}\n");
    let path = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("sverif-missing-{precision}.go"));
    fs::write(&path, source).unwrap();
    let output = std::process::Command::new("go")
        .current_dir("go")
        .args(["run", "-p=2"])
        .arg(path)
        .env("GOMAXPROCS", "2")
        .env("GOPROXY", "off")
        .output()
        .unwrap();
    assert!(
        !output.status.success(),
        "F4 missing wrappers unexpectedly compiled"
    );
    let errors = String::from_utf8(output.stderr).unwrap();
    for name in missing {
        assert!(
            errors.contains(&format!("undefined: c.{name}{suffix}")),
            "missing explicit F4 failure: {errors}"
        );
    }
    eprintln!("SVERIF F4 {precision}: six absent cgo wrappers each fail compilation as recorded");
}

#[test]
fn d5_gate_excel_lint_reads_each_filename_and_rejects_bad_suppressions() {
    let gate = fs::read_to_string("tools/gate.sh").unwrap();
    let block = gate
        .split("step \"Excel: eslint (typescript-eslint strict) and prettier --check\"")
        .nth(1)
        .unwrap()
        .split("require_tool eslint")
        .next()
        .unwrap();
    let actual = std::process::Command::new("bash")
        .args(["-euo", "pipefail", "-c", block])
        .output()
        .unwrap();
    assert!(
        actual.status.success(),
        "actual Excel filename dispatch failed"
    );
    let directory = "target/sverif-gate";
    fs::create_dir_all(directory).unwrap();
    let script = block.replace("excel/", &format!("{directory}/"));
    for (comment, success) in [
        (
            "// eslint-disable-next-line no-console -- checked diagnostic\n",
            true,
        ),
        ("// eslint-disable\n", false),
    ] {
        fs::write(format!("{directory}/lint probe.ts"), comment).unwrap();
        let result = std::process::Command::new("bash")
            .args(["-euo", "pipefail", "-c", &script])
            .output()
            .unwrap();
        assert_eq!(
            result.status.success(),
            success,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
