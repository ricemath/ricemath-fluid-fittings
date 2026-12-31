//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fluid_fittings::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

// not here: isa_1932_nozzle_coefficient: withdrawn (docs/withdrawn.txt), no value is tested
// not here: long_radius_nozzle_coefficient: withdrawn (docs/withdrawn.txt), no value is tested
// not here: venturi_nozzle_coefficient: withdrawn (docs/withdrawn.txt), no value is tested
// not here: orifice_quarter_circle_coefficient: withdrawn (docs/withdrawn.txt), no value is tested
// not here: cv_to_kv: withdrawn (docs/withdrawn.txt), no value is tested
// not here: kv_to_cv: withdrawn (docs/withdrawn.txt), no value is tested
// not here: k_to_kv: withdrawn (docs/withdrawn.txt), no value is tested
// not here: kv_to_k: withdrawn (docs/withdrawn.txt), no value is tested
// not here: error_kind: takes an error value, no number argument
// not here: error_kind_name: takes a code, no number argument
// not here: batch_kernel: internal helper of the batch module, no public number argument
// not here: version: no argument

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn fittings() {
    sweeps! {
        change_k_basis(a = 0.5, b = 0.1, c = 0.05) => change_k_basis(a, b, c);
        pressure_drop(a = 0.5, b = 998.0, c = 2.0) => pressure_drop(a, b, c);
        k_from_pressure_drop(a = 1000.0, b = 998.0, c = 2.0) => k_from_pressure_drop(a, b, c);
        bend_rounded(a = 0.1, b = 0.2, c = 45.0, d = 0.02) => bend_rounded(a, b, c, d);
        bend_miter(a = 45.0) => bend_miter(a);
        contraction_sudden(a = 0.1, b = 0.05) => contraction_sudden(a, b);
        contraction_rounded(a = 0.1, b = 0.05, c = 0.01) => contraction_rounded(a, b, c);
        contraction_conical(a = 0.1, b = 0.05, c = 30.0, d = 0.02) => contraction_conical(a, b, c, d);
        contraction_beveled(a = 0.1, b = 0.05, c = 0.05, d = 30.0) => contraction_beveled(a, b, c, d);
        diffuser_conical(a = 0.05, b = 0.1, c = 20.0, d = 0.02) => diffuser_conical(a, b, c, d);
        diffuser_curved(a = 0.05, b = 0.1, c = 0.3) => diffuser_curved(a, b, c);
        diffuser_pipe_reducer(a = 0.05, b = 0.1, c = 0.3, d = 0.02, e = 0.02) => diffuser_pipe_reducer(a, b, c, d, e);
        entrance_rounded(a = 0.1, b = 0.01) => entrance_rounded(a, b);
        entrance_angled(a = 30.0) => entrance_angled(a);
        entrance_beveled(a = 0.1, b = 0.01, c = 30.0) => entrance_beveled(a, b, c);
        entrance_beveled_orifice(a = 0.1, b = 0.08, c = 0.01, d = 30.0) => entrance_beveled_orifice(a, b, c, d);
        entrance_distance(a = 0.1, b = 0.01) => entrance_distance(a, b);
        expansion_sudden(a = 0.05, b = 0.1) => expansion_sudden(a, b);
        cv_to_k(a = 100.0, b = 0.1) => cv_to_k(a, b);
        k_to_cv(a = 1.5, b = 0.1) => k_to_cv(a, b);
    }
    assert!(entrance_sharp::<f64>().is_finite());
    assert!(exit_normal::<f64>().is_finite());
}

#[test]
fn meters() {
    sweeps! {
        orifice_coefficient(a = 0.1, b = 0.05, c = 1.0e5) => orifice_coefficient(a, b, c, Taps::Flange);
        orifice_expansibility(a = 0.1, b = 0.05, c = 2.0e5, d = 1.9e5, e = 1.4) => orifice_expansibility(a, b, c, d, e);
        orifice_pressure_loss(a = 0.1, b = 0.05, c = 0.6, d = 10000.0) => orifice_pressure_loss(a, b, c, d);
        orifice_loss_coefficient(a = 0.1, b = 0.05, c = 0.6) => orifice_loss_coefficient(a, b, c);
        orifice_coefficient_from_loss(a = 0.1, b = 0.05, c = 10.0) => orifice_coefficient_from_loss(a, b, c);
        nozzle_expansibility(a = 0.1, b = 0.05, c = 2.0e5, d = 1.9e5, e = 1.4) => nozzle_expansibility(a, b, c, d, e);
        mass_flow(a = 0.1, b = 0.05, c = 10000.0, d = 998.0, e = 1.0e-3, f = 1.0)
            => mass_flow(Meter::Orifice(Taps::Corner), a, b, c, d, e, f);
        differential_pressure(a = 0.1, b = 0.05, c = 5.0, d = 998.0, e = 1.0e-3, f = 1.0)
            => differential_pressure(Meter::Orifice(Taps::Corner), a, b, c, d, e, f);
    }
}

#[test]
fn wrong_lengths_and_empty_lists() {
    let mut out = [Err(Error::NoValue { reason: "" }); 2];
    let mut none: [Result<f64, Error>; 0] = [];
    assert!(expansion_sudden_batch::<f64>(&[], &[], &mut none).is_ok());
    assert!(expansion_sudden_batch(&[0.05_f64], &[0.1], &mut out).is_err());
    assert!(expansion_sudden_batch(&[0.05_f64, 0.1], &[0.1], &mut out).is_err());
    assert!(change_k_basis_batch(&[1.0_f64, 1.0], &[0.1], &[0.1, 0.1], &mut out).is_err());
    assert!(pressure_drop_batch(&[1.0_f64, 1.0], &[1.0, 1.0], &[1.0, 1.0, 1.0], &mut out).is_err());
    assert!(k_from_pressure_drop_batch(&[1.0_f64], &[1.0], &[1.0], &mut out).is_err());
}
