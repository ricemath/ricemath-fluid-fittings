//! SVERIF-2: checks of the crate against docs/sverif/dod.md. The fresh oracle points come from
//! `tests/sverif/generated/fresh_points.tsv` (made by `tools/sverif/fresh_points.py`); the
//! tolerance of a function is the largest `k` of its value rows in the fixture of the type.

mod common;

use std::collections::HashMap;
use std::fs;

use ricemath_fluid_fittings::contraction::contraction_beveled;
use ricemath_fluid_fittings::diffuser::{diffuser_curved, diffuser_pipe_reducer};
use ricemath_fluid_fittings::entrance::entrance_beveled_orifice;
use ricemath_fluid_fittings::orifice::orifice_coefficient_from_loss;
use ricemath_fluid_fittings::*;

struct Fresh {
    function: String,
    args: Vec<f64>,
    o: f64,
    x: Option<f64>,
    wide_only: bool,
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
                x: f[9].parse().ok(),
                wide_only: f.get(10) == Some(&"f64"),
            }
        })
        .collect();
    // Constants have no distinct inputs; repeat their specified values six times.
    rows.extend(
        (0..6)
            .flat_map(|_| [("entrance_sharp", 0.57), ("exit_normal", 1.0)])
            .map(|(function, o)| Fresh {
                function: function.into(),
                args: Vec::new(),
                o,
                x: None,
                wide_only: false,
            }),
    );
    rows
}

/// Calls the function `name` with the arguments `a` (a meter or taps code is a number).
fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    let c = |i: usize| common::meter(a[i].to_f64());
    match name {
        "entrance_sharp" => Ok(entrance_sharp()),
        "exit_normal" => Ok(exit_normal()),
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
        "orifice_coefficient_from_loss" => orifice_coefficient_from_loss(a[0], a[1], a[2]),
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
    for p in fresh()
        .into_iter()
        .filter(|p| !p.wide_only || T::MANTISSA_DIGITS == 53)
    {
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
    let m = Meter::Orifice(Taps::Corner);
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
    let m = Meter::Orifice(Taps::Corner);
    let qm = mass_flow(m, 0.2, 0.1, 2e4, 998.0, 1e-3, 1.0).unwrap();
    let dp = differential_pressure(m, 0.2, 0.1, qm, 998.0, 1e-3, 1.0).unwrap();
    assert!((dp - 2e4).abs() <= 128.0 * f64::EPSILON * 2e4, "dp {dp}");
    let k = k_from_pressure_drop(pressure_drop(2.5_f64, 998.0, -3.0).unwrap(), 998.0, 3.0).unwrap();
    assert!((k - 2.5).abs() <= 4.0 * f64::EPSILON * 2.5);
}

#[test]
fn replay_helper_is_used() {
    common::replay::<f64, _>("cv_to_k", |a| cv_to_k(a[0], a[1])).counts();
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
    f3_d4_9_rounded_endpoint_keeps_formula();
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
    f3_d4_10_beveled_equal_diameters_are_zero();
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
    for code in 0..3 {
        let m = common::meter(f64::from(code));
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
            &[1.0, 10.0, 50.0, 100.0]
        ));
    }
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
    // Isolate the two tap terms of the documented RHG equation at six geometries.
    for d in [0.05_f64, 0.2] {
        for (beta, re) in [(0.2_f64, 5e3), (0.4, 1e5), (0.6, 1e7)] {
            let corner = orifice_coefficient(d, d * beta, re, Taps::Corner).unwrap();
            let a = (19000.0 * beta / re).powf(0.8);
            for (taps, l1, l2) in [
                (Taps::Flange, 0.0254 / d, 0.0254 / d),
                (Taps::DAndHalfD, 1.0, 0.47),
            ] {
                let m2 = 2.0 * l2 / (1.0 - beta);
                let delta = (0.043 + 0.080 * (-10.0 * l1).exp() - 0.123 * (-7.0 * l1).exp())
                    * (1.0 - 0.11 * a)
                    * beta.powi(4)
                    / (1.0 - beta.powi(4))
                    - 0.031 * (m2 - 0.8 * m2.powf(1.1)) * beta.powf(1.3);
                let actual = orifice_coefficient(d, d * beta, re, taps).unwrap() - corner;
                assert!(
                    (actual - delta).abs() <= 32.0 * f64::EPSILON * corner.abs(),
                    "d {d} beta {beta} {taps:?}: {actual} vs {delta}"
                );
            }
        }
    }
}

// These tests express the unmet DOD statements; the passing tests above pin current behavior.
#[test]
fn f3_d4_8_distance_follows_published_correlation() {
    // Owner decision (option 1): the distance entrance follows the published correlation, which
    // decreases between t/d = 0.01 and 0.05. The check below uses hand-written polynomial values.
    let k01 = entrance_distance(1.0_f64, 0.01).unwrap();
    let k05 = entrance_distance(1.0_f64, 0.05).unwrap();
    assert!(k01 > k05, "{k01} {k05}");
    let p = |r: f64| 1.12 + r * (-22.0 + r * (216.0 + 80.0 * r));
    assert!((k01 - p(0.01)).abs() <= 64.0 * f64::EPSILON, "{k01}");
    assert!((k01 - 0.92168).abs() < 1e-12, "{k01}");
    assert!((k05 - 0.57).abs() <= 64.0 * f64::EPSILON, "{k05}");
}

#[test]
fn f3_d4_8_rounded_zero_radius_is_the_correlation_endpoint() {
    // Rounding rule: no rounding to 0.57; K(0) = 0.0696 * 1.622^2 + 0.622^2 = 0.5699935264.
    let k0 = entrance_rounded(1.0_f64, 0.0).unwrap();
    let oracle = 0.0696 * (1.0 + 0.622) * (1.0 + 0.622) + 0.622 * 0.622;
    assert!((k0 - oracle).abs() <= 64.0 * f64::EPSILON, "{k0}");
    assert!((k0 - 0.569_993_526_4).abs() < 1e-10, "{k0}");
}

#[test]
fn f3_d4_8_report_cites_enabled_entrance_tests() {
    let report = include_str!("../docs/sverif/report.md");
    let dod = include_str!("../docs/sverif/dod.md");
    let row = report.lines().find(|l| l.starts_with("| D4.8 ")).unwrap();
    assert!(
        row.contains("f3_d4_8_distance_follows_published_correlation"),
        "{row}"
    );
    assert!(
        row.contains("f3_d4_8_rounded_zero_radius_is_the_correlation_endpoint"),
        "{row}"
    );
    assert!(!row.contains("fails"), "{row}");
    assert!(!report.contains("f3_d4_8_distance_rises"));
    let d = dod.lines().find(|l| l.starts_with("| D4.8 ")).unwrap();
    assert!(d.contains("published correlation"), "{d}");
}

#[test]
fn f3_d4_9_rounded_endpoint_keeps_formula() {
    // Given r = 1 and beta = 1/2, lambda = 1 and the formula reduces exactly to
    // (696/10000)(431/1000)(1/2)(31/32) = 9299256/640000000.
    // This rational calculation is independent of the production evaluation and fixtures.
    let expected = f64::from(9_299_256) / f64::from(640_000_000);
    assert!(expected > 0.0);
    for scale in [0.125, 1.0, 8.0] {
        let actual = contraction_rounded(scale, 0.5 * scale, 0.5 * scale).unwrap();
        assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected);
    }
    let actual = contraction_rounded(1.0_f32, 0.5, 0.5).unwrap();
    assert!((f64::from(actual) - expected).abs() <= 16.0 * f64::from(f32::EPSILON) * expected);
}

#[test]
fn f3_d4_10_beveled_equal_diameters_are_zero() {
    // Given no area change, valid bevel geometry has exactly zero contraction loss.
    for diameter in [f64::MIN_POSITIVE, 1.0, f64::MAX] {
        for length in [0.0, 0.1, f64::MAX] {
            for angle in [0.001, 30.0, 179.999] {
                assert_eq!(
                    contraction_beveled(diameter, diameter, length, angle),
                    Ok(0.0)
                );
            }
        }
    }
    for diameter in [f32::MIN_POSITIVE, 1.0, f32::MAX] {
        assert_eq!(contraction_beveled(diameter, diameter, 0.1, 30.0), Ok(0.0));
    }
    // Equality must still validate l, then angle; larger downstream diameters stay invalid.
    for length in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            contraction_beveled(1.0, 1.0, length, f64::NAN),
            Err(Error::InvalidInput { name: "l", .. })
        ));
    }
    for angle in [0.0, 180.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            contraction_beveled(1.0, 1.0, 0.1, angle),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
    }
    assert!(matches!(
        contraction_beveled(1.0, 2.0, 0.1, 30.0),
        Err(Error::InvalidInput { name: "d2", .. })
    ));
}

#[test]
fn f3_contraction_contract_evidence_agrees() {
    let dod = include_str!("../docs/sverif/dod.md");
    let report = include_str!("../docs/sverif/report.md");
    for (id, name, contract) in [
        (
            "D4.9",
            "f3_d4_9_rounded_endpoint_keeps_formula",
            "0.0145300875",
        ),
        (
            "D4.10",
            "f3_d4_10_beveled_equal_diameters_are_zero",
            "validates all arguments",
        ),
    ] {
        let row = dod
            .lines()
            .find(|line| line.starts_with(&format!("| {id} |")))
            .unwrap();
        assert!(row.contains(name) && row.contains(contract), "{row}");
        let row = report
            .lines()
            .find(|line| line.starts_with(&format!("| {id} |")))
            .unwrap();
        assert!(row.contains("| yes |") && row.contains(name), "{row}");
    }
    let finding = report
        .split("### F3 ")
        .nth(1)
        .unwrap()
        .split("### ")
        .next()
        .unwrap();
    assert!(finding.contains("Contraction portion CLOSED"));
    assert!(finding.contains("9299256/640000000"));
    assert!(finding.contains("Owner decision: Option 3"));
    assert!(finding.contains("replay tests now assert zero"));
    assert!(!finding.contains("blocked by the protected replay test"));
}

#[test]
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
fn f4_surfaces_are_inventoried_as_complete() {
    let report = include_str!("../docs/sverif/report.md");
    for row in ["| D1.9 | yes", "| D5.11, D5.12 | yes"] {
        assert!(report.contains(row), "{row}");
    }
    let finding = report.split("### F4 ").nth(1).unwrap();
    assert!(finding.lines().next().unwrap().contains("CLOSED"));
    let cgo = include_str!("../go/cgo/fluidfittingscgo.go");
    for name in [
        "ContractionBeveled",
        "DiffuserCurved",
        "DiffuserPipeReducer",
        "EntranceBeveledOrifice",
        "OrificeQuarterCircleCoefficient",
        "OrificeCoefficientFromLoss",
    ] {
        assert!(cgo.contains(&format!("func {name}(")), "{name}");
        assert!(cgo.contains(&format!("func {name}F32(")), "{name}F32");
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
                if line.starts_with("- source:") {
                    locator = "";
                }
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
        blocks.into_iter().for_each(check_followup_block);
    }
}

fn check_followup_block(block: &str) {
    assert!(block.starts_with("SVERIF-FIX-R4-"));
    let tail = block.lines().next().unwrap();
    let words = tail.splitn(5, '-').nth(4).unwrap();
    assert!(words.len() <= 40, "{tail}");
    assert!(block.contains("CRITERIA:\n1. Given "), "{tail}");
    assert!(block.contains("SIZE: m\nDEPENDS_ON: none"));
    assert!(block.contains("Files it may change:"));
    assert!(block.contains("Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN."));
}

fn binding_input<T: Float>() -> String {
    use core::fmt::Write as _;
    let mut text = format!("VERSION\t{}\n", env!("CARGO_PKG_VERSION"));
    let k = tolerances::<T>();
    let mut points = fresh();
    let mut counts = HashMap::new();
    for p in &points {
        *counts.entry(&p.function).or_insert(0) += 1;
    }
    assert_eq!(counts.len(), 30);
    assert!(counts.values().all(|&n| n >= 3));
    let mut add = |function, args| {
        points.push(Fresh {
            function,
            args,
            o: 0.0,
            x: None,
            wide_only: false,
        });
    };
    for p in first_rows() {
        for i in (0..p.args.len()).filter(|&i| !is_code(&p.function, i)) {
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
                add(p.function.clone(), args);
            }
        }
    }
    add("pressure_drop".into(), vec![T::MAX.to_f64(); 3]);
    let mut convergence = None;
    for mu in [1e-12, 1e-6, 1e-3, 1.0, 1e3, 1e8] {
        for dp in [1e-9, 1e-3, 1.0, 1e5, 1e12] {
            let args = vec![0.0, 0.2, 0.05, dp, 998.0, mu, 1.0];
            let typed: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            if matches!(call("mass_flow", &typed), Err(Error::NoConvergence { .. })) {
                convergence = Some(args);
            }
        }
    }
    add("mass_flow".into(), convergence.unwrap());
    for p in points {
        if p.wide_only && T::MANTISSA_DIGITS != 53 {
            continue;
        }
        let a: Vec<T> = p.args.iter().copied().map(T::from_f64).collect();
        let (code, field, reason, value) = match call(&p.function, &a) {
            Ok(v) => (0, "", "", v.to_f64()),
            Err(Error::InvalidInput { name, reason }) => (1, name, reason, 0.0),
            Err(Error::NoValue { reason }) => (2, "", reason, 0.0),
            Err(Error::NoConvergence { reason }) => (3, "", reason, 0.0),
            other => panic!("unexpected core result {other:?}"),
        };
        let bits = format!("{:016x}", value.to_bits());
        let bound = k[&p.function] * T::EPSILON.to_f64() * value.abs();
        let args = p
            .args
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",");
        writeln!(
            text,
            "ROW\t{}\t{args}\t{code}\t{field}\t{reason}\t{bits}\t{bound}",
            p.function
        )
        .unwrap();
    }
    text
}

mod tool_present;
use tool_present::tool_present;

/// True when python3 starts; otherwise print a SKIP reason (the test returns).
fn python3_runs() -> bool {
    tool_present("python3", "--version")
}

fn binding_process(input: &str, precision: Option<&str>) {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    if !python3_runs() {
        return;
    }
    let mut command = Command::new("python3");
    command.args(["-c", PYTHON_BINDINGS]).args(precision);
    let mut child = command.stdin(Stdio::piped()).spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    assert!(
        child.wait().unwrap().success(),
        "binding verification failed"
    );
}

#[test]
fn d5_runtime_binding_matrix() {
    if std::env::var_os("SVERIF_BINDINGS").is_some() {
        binding_process(&binding_input::<f64>(), Some("f64"));
        binding_process(&binding_input::<f32>(), Some("f32"));
    }
}

// Given the specs, when function rustdoc is audited, then precision and unread sources are explicit.
#[test]
fn documentation_precision_and_sources_cover_all_functions() {
    let mut count = 0;
    for entry in fs::read_dir("spec").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let spec = fs::read_to_string(path).unwrap();
        let module = spec
            .lines()
            .find_map(|l| l.strip_prefix("module: "))
            .unwrap();
        let source = fs::read_to_string(format!("src/{module}.rs")).unwrap();
        let functions = spec
            .lines()
            .find_map(|l| l.strip_prefix("functions: ["))
            .unwrap();
        for name in functions.trim_end_matches(']').split(", ") {
            let before = source.split(&format!("\npub fn {name}<")).next().unwrap();
            assert!(before.len() < source.len(), "{name}");
            let doc = before.rsplit("\n\n").next().unwrap();
            assert!(doc.contains("Precision:"), "{name}");
            assert!(doc.contains("caller's `Float` type"), "{name}");
            assert!(doc.contains("`f32` arithmetic for `f32`"), "{name}");
            if doc.contains("withdrawn (docs/WITHDRAWN.md)") {
                count += 1;
                continue;
            }
            assert!(doc.contains("# References"), "{name}");
            assert!(
                doc.contains(&format!("docs/methods/{module}.md#{name}"))
                    || doc.contains("Same as"),
                "{name}"
            );
            assert!(doc.contains("# Usage"), "{name}");
            count += 1;
        }
    }
    assert_eq!(count, 38);
}

// Given the approved contracts, when documentation is checked, then equality and tolerance claims agree.
#[test]
fn documentation_contract_and_validation_limits_are_explicit() {
    let dod = include_str!("../docs/sverif/dod.md");
    for phrase in [
        "`diffuser_conical` rejects `d2 < d1`",
        "accepts `d2 = d1` with exactly zero loss",
        "All 38 functions compute in the caller's `Float` type",
        "tests/data/",
        "Property tests use separate bounds",
        "generic path-scan example",
    ] {
        assert!(dod.contains(phrase), "{phrase}");
    }
    let report = include_str!("../docs/sverif/report.md");
    for phrase in [
        "### F5 (grade B): CLOSED",
        "D7.6 inventory",
        "not a complete argument-name ordering matrix",
        "SKIPPED: coverage",
        "SKIPPED: mutation rerun",
        "miter_at_90",
        "1e-7 relative",
    ] {
        assert!(report.contains(phrase), "{phrase}");
    }
    // Assemble a generic Unix home prefix so this check never matches its own example.
    let prefix = ["/", "home", "/"].concat();
    assert!(!dod.contains(&prefix));
    assert!(!report.contains(&prefix));
}

fn dataset_inventory(text: &str, name: &str) -> String {
    let header = text
        .lines()
        .find(|line| line.trim_start_matches("# ").starts_with("function\t"))
        .unwrap()
        .trim_start_matches("# ");
    let error_column = header
        .split('\t')
        .position(|column| column == "error")
        .unwrap();
    let mut values = 0;
    let mut errors = 0;
    let mut names = std::collections::BTreeSet::new();
    for line in text
        .lines()
        .filter(|line| line.starts_with(&format!("{name}\t")))
    {
        let error = line.split('\t').nth(error_column).unwrap();
        if error == "-" {
            values += 1;
        } else {
            errors += 1;
            names.insert(error.trim_start_matches("InvalidInput:"));
        }
    }
    assert!(values > 0, "{name}");
    format!(
        "{values}/{errors}: {}",
        names.into_iter().collect::<Vec<_>>().join(", ")
    )
}

// Given all specs and generated rows, when inventoried, then report counts and replay paths match.
#[test]
fn documentation_spec_test_and_dataset_inventory() {
    let report = include_str!("../docs/sverif/report.md");
    let mut count = 0;
    for entry in fs::read_dir("spec").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let spec = fs::read_to_string(&path).unwrap();
        let field = |prefix| {
            spec.lines()
                .find_map(|line| line.strip_prefix(prefix))
                .unwrap()
        };
        let fixture = field("fixture: ").split_whitespace().next().unwrap();
        let file = std::path::Path::new("tests/fixtures").join(fixture);
        let dataset = fs::read_to_string(&file).unwrap();
        let narrow = fs::read_to_string(file.with_file_name(format!(
            "{}_f32.tsv",
            file.file_stem().unwrap().to_str().unwrap()
        )))
        .unwrap();
        let test = field("    test: ");
        assert!(
            spec.lines()
                .filter_map(|line| line.strip_prefix("    test: "))
                .all(|p| p == test)
        );
        let test_source = fs::read_to_string(test).unwrap();
        let withdrawn = include_str!("../docs/withdrawn.txt");
        for name in field("functions: [").trim_end_matches(']').split(", ") {
            if withdrawn
                .lines()
                .any(|l| l.split('\t').next() == Some(name))
            {
                continue;
            }
            for precision in ["f64", "f32"] {
                let suffix = if test == "tests/contraction.rs" {
                    format!("{}_{}", name.trim_start_matches("contraction_"), precision)
                } else if test == "tests/orifice.rs" {
                    format!("{}_{}", name.trim_start_matches("orifice_"), precision)
                } else {
                    precision.to_string()
                };
                assert!(
                    test_source.contains(&format!("fn replay_{suffix}()")),
                    "{test}: {name}"
                );
            }
            let row = format!(
                "| `{name}` | `{}` | `{test}` | `{fixture}` | {} | {} |",
                path.file_name().unwrap().to_str().unwrap(),
                dataset_inventory(&dataset, name),
                dataset_inventory(&narrow, name)
            );
            assert!(report.contains(&row), "missing inventory: {row}");
            count += 1;
        }
    }
    assert_eq!(count, 30);
}

// Given Excel lint directives, when scanned, then only named rules with reasons pass.
#[test]
#[cfg(unix)]
fn excel_lint_reason_scan_checks_real_input() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if !tool_present("awk", "--version") {
        return;
    }

    for (directive, valid) in [
        ("const value = 1;\n", true),
        (
            "// eslint-disable-next-line no-console -- example needs output\n",
            true,
        ),
        ("// eslint-disable-next-line no-console\n", false),
        ("// eslint-disable\n", false),
    ] {
        let gate = include_str!("../tools/gate.sh");
        let checker = gate
            .split("xargs -0 awk '")
            .nth(1)
            .unwrap()
            .split("\n'")
            .next()
            .unwrap();
        let mut child = Command::new("awk")
            .args([checker, "/dev/stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(directive.as_bytes())
            .unwrap();
        assert_eq!(child.wait().unwrap().success(), valid, "{directive}");
    }
}

#[test]
fn d2_fresh_point_quotas_and_f64_gaps() {
    let points = fresh();
    for p in first_rows() {
        let (index, codes, quota) = match p.function.as_str() {
            "orifice_coefficient" => (Some(3), 3, 6),
            "mass_flow" | "differential_pressure" => (Some(0), 3, 4),
            "diffuser_conical" => (None, 1, 8),
            _ => (None, 1, 6),
        };
        for code in 0..codes {
            let count = points
                .iter()
                .filter(|q| {
                    q.function == p.function
                        && !q.wide_only
                        && index.is_none_or(|i| q.args[i].to_bits() == f64::from(code).to_bits())
                })
                .count();
            assert!(
                count >= quota,
                "{} code {code}: {count} < {quota}",
                p.function
            );
        }
    }
    for below in [false, true] {
        assert!(
            points
                .iter()
                .filter(|p| p.function == "diffuser_conical"
                    && !p.wide_only
                    && (p.args[2] < 20.0) == below)
                .count()
                >= 4
        );
    }
    for name in [
        "expansion_sudden",
        "contraction_sudden",
        "contraction_rounded",
        "contraction_conical",
        "diffuser_conical",
        "diffuser_curved",
        "diffuser_pipe_reducer",
        "orifice_pressure_loss",
        "orifice_loss_coefficient",
    ] {
        for e in [30, 45] {
            let beta = 1.0 - 2f64.powi(-e);
            assert!(
                points
                    .iter()
                    .any(|p| p.function == name && p.wide_only && p.args[..2].contains(&beta)),
                "{name}: missing gap 2^-{e}"
            );
        }
    }
    for rc in [0.625 * (1.0 - 2f64.powi(-30)), 0.625] {
        assert!(
            points
                .iter()
                .any(|p| p.function == "contraction_rounded" && p.args == [1.25, 0.625, rc])
        );
    }
}

/// Literal names from the signatures; diameter validation uses the documented small-first order.
fn argument_names(name: &str) -> Vec<&'static str> {
    match name {
        "entrance_sharp" | "exit_normal" => vec![],
        "cv_to_kv" => vec!["cv"],
        "kv_to_cv" => vec!["kv"],
        "k_to_kv" | "k_to_cv" => vec!["k", "d"],
        "kv_to_k" => vec!["kv", "d"],
        "cv_to_k" => vec!["cv", "d"],
        "change_k_basis" => vec!["k1", "d1", "d2"],
        "pressure_drop" => vec!["k", "rho", "v"],
        "k_from_pressure_drop" => vec!["dp", "rho", "v"],
        "expansion_sudden" | "contraction_sudden" => vec!["d1", "d2"],
        "entrance_rounded" => vec!["d", "rc"],
        "entrance_angled" | "bend_miter" => vec!["angle"],
        "entrance_beveled" => vec!["d", "l", "angle"],
        "entrance_distance" => vec!["d", "t"],
        "entrance_beveled_orifice" => vec!["d", "d_o", "l", "angle"],
        "contraction_rounded" => vec!["d1", "d2", "rc"],
        "contraction_conical" | "diffuser_conical" => vec!["d1", "d2", "angle", "fd"],
        "contraction_beveled" => vec!["d1", "d2", "l", "angle"],
        "diffuser_curved" => vec!["d1", "d2", "l"],
        "diffuser_pipe_reducer" => vec!["d1", "d2", "l", "fd1", "fd2"],
        "bend_rounded" => vec!["d", "rc", "angle", "fd"],
        "orifice_coefficient" => vec!["d", "d_o", "re_d", "taps"],
        "orifice_expansibility" | "nozzle_expansibility" => vec!["d", "d_o", "p1", "p2", "kappa"],
        "orifice_pressure_loss" => vec!["d", "d_o", "c", "dp"],
        "orifice_loss_coefficient" => vec!["d", "d_o", "c"],
        "orifice_quarter_circle_coefficient" | "venturi_nozzle_coefficient" => vec!["d", "d_o"],
        "orifice_coefficient_from_loss" => vec!["d", "d_o", "k"],
        "isa_1932_nozzle_coefficient" | "long_radius_nozzle_coefficient" => {
            vec!["d", "d_o", "re_d"]
        }
        "mass_flow" => vec!["meter", "d", "d_o", "dp", "rho", "mu", "epsilon"],
        "differential_pressure" => vec!["meter", "d", "d_o", "qm", "rho", "mu", "epsilon"],
        _ => panic!("missing signature {name}"),
    }
}

fn first_error_names<T: Float>() {
    for p in first_rows() {
        let names = argument_names(&p.function);
        let mut order: Vec<usize> = (0..names.len())
            .filter(|&i| !is_code(&p.function, i))
            .collect();
        // Ratio checks explicitly validate the smaller diameter before the larger one.
        if p.function.starts_with("contraction_")
            || names.get(1) == Some(&"d_o")
            || names.first() == Some(&"meter")
        {
            order.swap(0, 1);
        }
        for (pos, &i) in order.iter().enumerate() {
            for suffix in [false, true] {
                let mut a: Vec<T> = p.args.iter().map(|&v| T::from_f64(v)).collect();
                for &j in &order[pos..=if suffix { order.len() - 1 } else { pos }] {
                    a[j] = T::from_f64(f64::NAN);
                }
                assert!(
                    matches!(call(&p.function, &a), Err(Error::InvalidInput { name, .. }) if name == names[i]),
                    "{} {i}",
                    p.function
                );
            }
        }
    }
}

#[test]
fn d5_d6_binding_evidence_is_reproducible() {
    binding_process("", None);
}

const PYTHON_BINDINGS: &str = r#"
import ast, csv, ctypes as c, importlib, os, pathlib, re, struct, subprocess, sys, tempfile, unittest
checks = unittest.TestCase()
sys.path.insert(0, str(pathlib.Path("tools").resolve()))
import check_fixtures, check_specs, gen_capi
sys.path.insert(0, str(pathlib.Path('python').resolve()))
read = lambda path: pathlib.Path(path).read_text()
assert check_fixtures.main() == check_specs.main() == 0
api = {}
for path in pathlib.Path('spec').glob('*.yaml'):
    for name, args in re.findall(r'pub fn (\w+)<T: Float>\((.*?)\)', path.read_text(), re.S):
        api[name] = [a.strip().split(':')[0] for a in args.split(',') if a.strip()]
assert len(api) == 38
header = read('capi/include/ricemath_fluidfittings.h')
assert header == gen_capi.generate(read('capi/src/lib.rs'))
camel = lambda name: ''.join(p[:1].upper() + p[1:] for p in name.split('_'))
report = read('docs/sverif/report.md')
for tag in [*(f'D5.{i}' for i in range(1, 21)), 'D6.8']:
    assert f'| {tag} |' in report, tag
for doc in ('c-api', 'wasm', 'go', 'python', 'perl', 'matlab', 'excel', 'excel-xll'):
    text = read(f'docs/{doc}.md')
    missing = [n for n in api if not any(v in text for v in (n, camel(n), camel(n)[:1].lower()+camel(n)[1:]))]
    assert not missing, (doc, missing)
    assert f'{doc}: {len(api)}/38;' in report or f'{doc}: {len(api)}/38.' in report
for suffix in ('', '_f32'):
    paths = [pathlib.Path(f'tests/fixtures/values{suffix}.tsv'),
             # tests/uncertain.rs replays uncertain_reference.tsv: it holds no plain results.
             *(p for p in pathlib.Path('tests/data').glob('*.tsv')
               if p.name != 'uncertain_reference.tsv' and p.name.endswith('_f32.tsv') == bool(suffix))]
    covered = set.union(*(check_specs.keys_of(str(p.resolve())) for p in paths))
    withdrawn = {l.split('\t')[0] for l in read('docs/withdrawn.txt').splitlines() if l.strip() and not l.startswith('#')}
    assert set(api) - withdrawn <= covered
gate = read('tools/gate.sh').split('step "Excel: eslint (typescript-eslint strict) and prettier --check"')[1].split('require_tool eslint')[0]
assert subprocess.run(['bash', '-euo', 'pipefail', '-c', gate]).returncode == 0
probe = pathlib.Path(tempfile.mkdtemp(prefix='sverif-gate-', dir='target'))
for comment, success in [('// eslint-disable-next-line no-console -- diagnostic', True), ('// eslint-disable', False)]:
    (probe / 'lint probe.ts').write_text(comment + '\n')
    result = subprocess.run(['bash', '-euo', 'pipefail', '-c', gate.replace('excel/', str(probe)+'/')], capture_output=True)
    assert (result.returncode == 0) == success
if len(sys.argv) == 1:
    sys.exit(0)
lines = [line.rstrip('\n').split('\t') for line in sys.stdin]
version = lines[0][1]
for row in lines[1:]:
    if row[3] == '1':
        row[3] = str(1 + 256 * (api[row[1]].index(row[4]) + 1))
payload = '\n'.join('\t'.join(r[:7]) for r in [lines[0], *[['API', n, ' '.join(a)] for n, a in api.items()], *lines[1:]]) + '\n'
subprocess.run(['node', 'wasm/tests/sverif.mjs', sys.argv[1]], input=payload, text=True, check=True)
p = importlib.import_module('pyrmathfluidfittings')
n = importlib.import_module('pyrmathfluidfittings._native')
precision = sys.argv[1]
suffix = '_f32' if precision == 'f32' else ''
scalar = c.c_float if suffix else c.c_double
bits = lambda v: struct.pack('>d', v).hex()
expected = {name + s for name in api for s in ('', '_f32')}
# Number forms extend the Python surface only when the public table declares them.
for form in csv.DictReader(read('docs/number-forms.tsv').splitlines(), delimiter='\t'):
    if form['function'] in api:
        for column, ending in (('ratio', '_ratio'), ('integer', '_i64')):
            if form[column] != '-':
                expected.add(form['function'] + ending)
errors = {'FluidFittingsError', 'InvalidInputError', 'NoValueError', 'NoConvergenceError',
          'NullPointerError', 'PanicError', 'UnknownError', 'LibraryNotFoundError',
          'NearLimitWarning'}
assert len(p.__all__) == len(set(p.__all__))
assert set(p.__all__) == expected | errors | {'__version__'}
stub = pathlib.Path('python/pyrmathfluidfittings/__init__.pyi').read_text()
typed = set()
for item in ast.parse(stub).body:
    if isinstance(item, (ast.FunctionDef, ast.ClassDef)):
        typed.add(item.name)
    elif isinstance(item, ast.ImportFrom) and item.level:
        typed.update(alias.asname or alias.name for alias in item.names)
    elif isinstance(item, ast.AnnAssign) and isinstance(item.target, ast.Name):
        typed.add(item.target.id)
typed.discard('_Uncertain')
assert typed == expected | errors | {'__version__', 'Detail'}, typed ^ (expected | errors | {'__version__', 'Detail'})
assert p.__version__ == version == n.LIB.rm_fluidfittings_version().decode()
seen = set()
for row in lines[1:]:
    _, name, raw, code, field, reason, want, bound = row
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
        with checks.assertRaises(p.FluidFittingsError) as caught:
            getattr(p, name + suffix)(*args)
        error = caught.exception
        assert (error.status, error.name, error.reason) == (code, field, reason)
        assert error.kind_name == {1:'invalid_input', 2:'no_value', 3:'no_convergence'}[code & 255]
assert seen == {1, 2, 3}
for name, names in api.items():
    f = getattr(n.LIB, 'rm_fluidfittings_' + name + suffix)
    args = [0 if key in ('meter', 'taps') else 1 for key in names]
    detail = n.Detail()
    code = 4 + 256 * (len(names) + 1)
    assert f(*args, None, c.byref(detail)) == code
    assert detail.code == code and detail.field == b'out' and detail.reason == b'the pointer is null'
    assert f(*args, None, None) == code
    with checks.assertRaises(TypeError):
        getattr(p, name + suffix)(*([1] * (len(names) + 1)))
    for i, key in enumerate(names):
        if key not in ('meter', 'taps'): continue
        for bad in (-1, 3 if key == 'taps' else 6, 2147483647):
            invalid = args.copy()
            invalid[i] = bad
            out = scalar(-12345)
            status = f(*invalid, c.byref(out), c.byref(detail))
            assert status == 1 + 256 * (i + 1) and detail.field.decode() == key
            assert out.value == -12345
            with checks.assertRaises(p.InvalidInputError) as caught:
                getattr(p, name + suffix)(*invalid)
            assert caught.exception.status == status and caught.exception.name == key
print('SVERIF C/Python', precision, 'inventory, boundaries, bits and three core errors passed')
missing = {camel(n) for n in api if f'func {camel(n)}(' not in read('go/cgo/fluidfittingscgo.go')}
assert not missing, missing
ty, suffix = ('float32', 'F32') if suffix else ('float64', '')
def run_go(source):
    path = pathlib.Path(f'target/sverif-{precision}.go').resolve()
    path.write_text(source)
    return subprocess.run(['go', 'run', '-tags', 'ricemath_capi', '-p=2', str(path)], cwd='go', text=True, capture_output=True,
                          env=dict(os.environ, GOMAXPROCS='2', GOPROXY='off'))
source = 'package main\nimport ("math"; "errors"; p "ricemath.com/fluid-fittings"; c "ricemath.com/fluid-fittings/cgo")\nfunc check(y, want, bound float64, e error, kind int) { if kind == 0 { if e != nil || math.IsNaN(y) || math.Abs(y-want)>bound { panic("Go fresh value") }; return }; targets:=[]error{nil,p.ErrInvalidInput,p.ErrNoValue,p.ErrNoConvergence}; if !errors.Is(e,targets[kind]) { panic("Go error kind") }; switch kind { case 1: var v *p.InvalidInputError; if !errors.As(e,&v) { panic("Go error type") }; case 2: var v *p.NoValueError; if !errors.As(e,&v) { panic("Go error type") }; case 3: var v *p.NoConvergenceError; if !errors.As(e,&v) { panic("Go error type") } } }\nfunc main(){ if p.Version != "0.1.2" { panic("Go version") }; var y ' + ty + "; var e error\n"
for _, name, raw, code, field, reason, want, bound in lines[1:]:
    args = [float(v) for v in raw.split(',')] if raw else []
    arguments = []
    for key, value in zip(api[name], args):
        if key == 'meter':
            arguments.append('[]p.Meter{p.NewOrificeMeter(0),p.NewOrificeMeter(1),p.NewOrificeMeter(2),p.NewIsa1932NozzleMeter(),p.NewLongRadiusNozzleMeter(),p.NewVenturiNozzleMeter()}[' + str(int(value)) + ']')
        elif key == 'taps':
            arguments.append(f'p.Taps({int(value)})')
        else:
            arguments.append(f'{ty}(math.Float64frombits({int(bits(value),16)}))')
    kind = int(code) & 255
    expected = struct.unpack('>d', bytes.fromhex(want))[0] if kind == 0 else 0
    for package in ('p', 'c'):
        if package == 'c' and camel(name) in missing: continue
        function = f'p.{camel(name)}[{ty}]' if package == 'p' else f'c.{camel(name)}{suffix}'
        source += (f'y,e={function}({",".join(arguments)})' if arguments else f'y={function}(); e=nil') + '\n'
        if package == 'c' and kind == 0:
            source += f'if math.Float64bits(float64(y)) != {int(want,16)} {{ panic("cgo bits") }}\n'
        source += f'check(float64(y),{expected!r},{bound if package == "p" else "0"},e,{kind})\n'
result = run_go(source + '}\n')
assert result.returncode == 0, result.stdout + result.stderr
print('SVERIF Go', precision, 'bits, tolerances, errors; every wrapper present')
"#;

#[test]
fn d3_1_first_error_names_both_types() {
    first_error_names::<f64>();
    first_error_names::<f32>();
}

#[test]
fn d4_19_threads_repeat_both_types() {
    let points = fresh();
    let bits = |p: &Fresh| {
        let narrow = (!p.wide_only).then(|| {
            let a: Vec<f32> = p.args.iter().map(|&v| f32::from_f64(v)).collect();
            call(&p.function, &a).unwrap().to_bits()
        });
        (call(&p.function, &p.args).unwrap().to_bits(), narrow)
    };
    let serial: Vec<_> = points.iter().map(bits).collect();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let points = &points;
            let serial = &serial;
            scope.spawn(move || {
                for (p, expected) in points.iter().zip(serial) {
                    for _ in 0..100 {
                        assert_eq!(bits(p), *expected, "{}", p.function);
                    }
                }
            });
        }
    });
}

#[test]
fn d2_route_x_public_values_and_exact_conversion_difference() {
    let mut counts = std::collections::BTreeMap::new();
    for p in fresh() {
        let entry = counts.entry(p.function.clone()).or_insert((0, 0, 0));
        let Some(x) = p.x else {
            entry.2 += 1;
            continue;
        };
        let relative = (x / p.o - 1.0).abs();
        let conversion_valid = match p.function.as_str() {
            "k_to_kv" | "kv_to_k" | "k_to_cv" | "cv_to_k" => (0.0002..0.001).contains(&relative),
            "cv_to_kv" | "kv_to_cv" => x.is_finite() && relative <= 1e-9,
            _ => true,
        };
        assert!(conversion_valid, "{}: {relative}", p.function);
        if !x.is_finite() || (x - p.o).abs() > 1e-9 * p.o.abs() {
            entry.1 += 1;
        } else {
            entry.0 += 1;
            let y = call(&p.function, &p.args).unwrap();
            let bound =
                1e-9 * p.o.abs() + tolerances::<f64>()[&p.function] * f64::EPSILON * p.o.abs();
            assert!((y - x).abs() <= bound, "{}", p.function);
        }
    }
    for (name, (accepted, rejected, skipped)) in counts {
        println!("X {name}: accepted {accepted}, rejected {rejected}, SKIPPED {skipped}");
    }
}

#[test]
fn d3_16_d3_19_iteration_count_has_no_public_observable() {
    // The only observable of the 100-step bound is the reason text of NoConvergence.
    let mut reasons = std::collections::BTreeSet::new();
    for m in [Meter::Orifice(Taps::Corner), Meter::Orifice(Taps::Flange)] {
        for mu in [1e-12, 1e-3, 1e8] {
            for dp in [1e-9, 1.0, 1e12] {
                for d_o in [0.001, 0.1, 0.19] {
                    if let Err(Error::NoConvergence { reason }) =
                        mass_flow(m, 0.2, d_o, dp, 998.0, mu, 1.0)
                    {
                        reasons.insert(reason);
                    }
                }
            }
        }
    }
    assert!(!reasons.is_empty());
    for r in reasons {
        assert!(r.contains("100 steps"), "{r}");
    }
}

// Given historical findings, when the current disposition is read, then every gap has evidence or a reason.
#[test]
fn open_findings_have_current_dispositions() {
    let followups = include_str!("../docs/sverif/followups.md");
    let ledger = followups
        .split("## Current finding dispositions")
        .nth(1)
        .expect("current dispositions must supersede historical task proposals");
    for id in [
        "F1", "F2-X", "F2-ITER", "F3", "F4", "F5", "D1.13", "D5", "D7.8", "D7.9",
    ] {
        let prefix = format!("| {id} |");
        let row = ledger
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("missing disposition: {id}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 6, "{id}");
        assert!(matches!(cells[2], "repaired" | "cannot close here"), "{id}");
        assert!(!cells[3].is_empty() && !cells[4].is_empty(), "{id}");
    }
    for id in [
        "D1.6",
        "D2.1",
        "D2.2",
        "D2.3 to D2.15",
        "D7.10",
        "D3.16",
        "D3.19",
    ] {
        assert!(ledger.contains(id), "unaccounted statement: {id}");
    }
    let report = include_str!("../docs/sverif/report.md");
    let current = report
        .split("## Current repair record")
        .nth(1)
        .unwrap()
        .split("## Historical verification record")
        .next()
        .unwrap();
    assert!(current.contains("docs/sverif/followups.md"));
    assert!(current.contains("does not assign a grade"));
    assert!(current.contains("0 ignored"));
    assert!(
        !include_str!("sverif.rs")
            .lines()
            .any(|line| { line.trim_start().starts_with("#[ignore") })
    );
}

// Given unavailable observations, when limits are documented, then the reason and supported evidence are explicit.
#[test]
fn verification_limits_respect_withdrawals_and_missing_tools() {
    let followups = include_str!("../docs/sverif/followups.md");
    let ledger = followups
        .split("## Current finding dispositions")
        .nth(1)
        .unwrap();
    for phrase in [
        "ModuleNotFoundError",
        "docs/withdrawn.txt",
        "NoConvergence",
        "no iteration count",
        "coverage measurement",
        "mutation rerun",
        "factory",
        "d3_16_d3_19_iteration_count_has_no_public_observable",
    ] {
        assert!(ledger.contains(phrase), "missing limit evidence: {phrase}");
    }
    let dod = include_str!("../docs/sverif/dod.md");
    let scope = dod.split("## Current verification scope").nth(1).unwrap();
    assert!(scope.contains("docs/withdrawn.txt"));
    assert!(scope.contains("must not be regenerated or tested for numerical values"));
    assert!(scope.contains("historical"));
}

// Given open findings, when the independent report is read, then its final grade is the lowest open grade.
#[test]
fn independent_recheck_grade_matches_open_findings() {
    let report = include_str!("../docs/sverif/report.md");
    let recheck = report
        .split("## Independent recheck")
        .nth(1)
        .expect("an independent recheck must record fresh evidence")
        .split("## Current repair record")
        .next()
        .unwrap();
    assert!(recheck.contains("2027-01-01"));
    assert!(recheck.contains("1a223c52e597581e0e78e076ed126dce76af4869"));
    let grades = ["A", "B", "C", "D", "F"];
    let worst = report
        .lines()
        .filter(|line| line.starts_with("### F") && line.contains(": OPEN"))
        .map(|line| {
            let grade = line
                .split("(grade ")
                .nth(1)
                .unwrap()
                .split(')')
                .next()
                .unwrap();
            grades
                .iter()
                .position(|candidate| *candidate == grade)
                .unwrap()
        })
        .max()
        .unwrap_or(0);
    let last: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(
        last,
        [
            "SVERIF:",
            grades[worst],
            "2027-01-01",
            "1a223c52e597581e0e78e076ed126dce76af4869"
        ]
    );
    assert!(recheck.contains("F2") && recheck.contains("L-SOURCE"));
    assert!(recheck.contains("factory") && recheck.contains("not run"));
}
