//! Tests of the orifice plate of ISO 5167-2: the replay of every fixture row with the routes
//! O, X and P, and properties (expansibility, pressure loss, the small-pipe term).

mod common;

use ricemath_fluid_fittings::orifice::{
    orifice_coefficient, orifice_expansibility, orifice_loss_coefficient, orifice_pressure_loss,
};
use ricemath_fluid_fittings::{Error, Float, Taps};

#[test]
fn replay_coefficient_f64() {
    let report = common::replay::<f64, _>("orifice_coefficient", |a| {
        orifice_coefficient(a[0], a[1], a[2], common::taps(a[3].to_f64()))
    });
    assert_eq!(report.counts(), (557, 17, 450));
}

#[test]
fn replay_coefficient_f32() {
    let report = common::replay::<f32, _>("orifice_coefficient", |a| {
        orifice_coefficient(a[0], a[1], a[2], common::taps(a[3].to_f64()))
    });
    assert_eq!(report.counts(), (557, 17, 450));
}

#[test]
fn replay_expansibility_f64() {
    let report = common::replay::<f64, _>("orifice_expansibility", |a| {
        orifice_expansibility(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!(report.counts(), (110, 26, 84));
}

#[test]
fn replay_expansibility_f32() {
    let report = common::replay::<f32, _>("orifice_expansibility", |a| {
        orifice_expansibility(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!(report.counts(), (98, 26, 72));
}

#[test]
fn replay_pressure_loss_f64() {
    let report = common::replay::<f64, _>("orifice_pressure_loss", |a| {
        orifice_pressure_loss(a[0], a[1], a[2], a[3])
    });
    assert_eq!(report.counts(), (79, 19, 58));
}

#[test]
fn replay_pressure_loss_f32() {
    let report = common::replay::<f32, _>("orifice_pressure_loss", |a| {
        orifice_pressure_loss(a[0], a[1], a[2], a[3])
    });
    assert_eq!(report.counts(), (79, 19, 60));
}

#[test]
fn replay_loss_coefficient_f64() {
    let report = common::replay::<f64, _>("orifice_loss_coefficient", |a| {
        orifice_loss_coefficient(a[0], a[1], a[2])
    });
    assert_eq!(report.counts(), (35, 15, 19));
}

#[test]
fn replay_loss_coefficient_f32() {
    let report = common::replay::<f32, _>("orifice_loss_coefficient", |a| {
        orifice_loss_coefficient(a[0], a[1], a[2])
    });
    assert_eq!(report.counts(), (35, 15, 20));
}

/// Route P: equal pressures give exactly 1, and expansibility falls as `p2` falls.
#[test]
fn expansibility_is_one_and_falls() {
    let d = 0.1_f64;
    let d_o = 0.05;
    let p1 = 1.0e5;
    let kappa = 1.4;
    let equal = orifice_expansibility(d, d_o, p1, p1, kappa).unwrap();
    assert_eq!(equal.to_bits(), 1.0_f64.to_bits());
    let mut previous = equal;
    for ratio in [0.99, 0.9, 0.8] {
        let eps = orifice_expansibility(d, d_o, p1, ratio * p1, kappa).unwrap();
        assert!(eps < previous, "{ratio}: {eps} not below {previous}");
        previous = eps;
    }
}

/// Route P: the permanent loss is between 0 and the measured differential pressure.
#[test]
fn pressure_loss_is_between_zero_and_dp() {
    let dp = 1_000.0_f64;
    let d = 0.1;
    for beta in [0.2, 0.5, 0.75] {
        for c in [0.6, 0.62] {
            let loss = orifice_pressure_loss(d, beta * d, c, dp).unwrap();
            assert!(loss >= 0.0, "{beta} {c}: {loss}");
            assert!(loss <= dp, "{beta} {c}: {loss}");
        }
    }
}

/// Route P: `C = 1` at `beta = 1` gives a loss coefficient of exactly 0.
#[test]
fn loss_coefficient_is_zero_when_beta_is_one() {
    assert_eq!(
        orifice_loss_coefficient(0.1_f64, 0.1, 1.0)
            .unwrap()
            .to_bits(),
        0
    );
}

/// Route P: the small-pipe term is 0 at `d = 0.07112`, so the neighbour agrees.
#[test]
fn small_pipe_term_vanishes_at_the_switch() {
    let re_d = 1.0e5_f64;
    let d = 0.07112;
    let d_near = 0.07112 * (1.0 - 1e-12);
    let at = orifice_coefficient(d, 0.5 * d, re_d, Taps::Corner).unwrap();
    let below = orifice_coefficient(d_near, 0.5 * d_near, re_d, Taps::Corner).unwrap();
    assert!((at - below).abs() <= 1e-9, "{at} {below}");
}

/// `d_o >= d` names `d_o`; `p2 > p1` names `p2`.
#[test]
fn rejected_inputs_name_the_argument() {
    assert!(matches!(
        orifice_coefficient(0.1_f64, 0.1, 1.0e5, Taps::Corner),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        orifice_coefficient(0.1_f64, 0.2, 1.0e5, Taps::Flange),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        orifice_expansibility(0.1_f64, 0.05, 1.0, 2.0, 1.4),
        Err(Error::InvalidInput { name: "p2", .. })
    ));
}
