//! Tests of the ISO 5167-3 nozzles: fixture replay on routes O, X and P, and route P properties.

mod common;

use ricemath_fluid_fittings::nozzle::nozzle_expansibility;
use ricemath_fluid_fittings::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 1] {
    [common::replay::<T, _>("nozzle_expansibility", |a| {
        nozzle_expansibility(a[0], a[1], a[2], a[3], a[4])
    })
    .counts()]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(90, 27, 54)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(81, 27, 54)]);
}

/// Route P: equal pressures give exactly 1, and the factor is in (0, 1) and falls as `p2` falls.
#[test]
fn expansibility_falls_as_the_pressure_ratio_falls() {
    let d = 0.1_f64;
    let d_o = 0.05_f64;
    let p1 = 1.0_f64;
    let kappa = 1.4_f64;
    let equal = nozzle_expansibility(d, d_o, p1, p1, kappa).unwrap();
    assert_eq!(equal.to_bits(), 1.0_f64.to_bits());
    let mut previous = equal;
    for ratio in [0.999_f64, 0.9, 0.8] {
        let eps = nozzle_expansibility(d, d_o, p1, p1 * ratio, kappa).unwrap();
        assert!(eps > 0.0 && eps < 1.0, "{ratio}: {eps}");
        assert!(eps < previous, "{ratio}: {eps} then {previous}");
        previous = eps;
    }
}

/// Route P: a pressure ratio of `1 - 1e-10` stays within `1e-9` of 1 (the plain form loses bits).
#[test]
fn expansibility_near_equal_pressures() {
    let p1 = 1.0_f64;
    let p2 = 1.0 - 1e-10;
    let eps = nozzle_expansibility(0.1, 0.05, p1, p2, 1.4).unwrap();
    assert!((eps - 1.0).abs() <= 1e-9, "{eps}");
}

/// The input checks name `d_o` when `d_o >= d`, `kappa` when `kappa = 1`, and `p2` when `p2 > p1`.
#[test]
fn input_checks() {
    assert!(matches!(
        nozzle_expansibility(0.1_f64, 0.1, 1.0e5, 9.0e4, 1.4),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        nozzle_expansibility(0.1_f64, 0.05, 1.0e5, 9.0e4, 1.0),
        Err(Error::InvalidInput { name: "kappa", .. })
    ));
    assert!(matches!(
        nozzle_expansibility(0.1_f64, 0.05, 1.0e5, 1.1e5, 1.4),
        Err(Error::InvalidInput { name: "p2", .. })
    ));
}
