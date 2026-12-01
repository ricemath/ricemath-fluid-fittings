//! Tests of the ISO 5167-3 nozzles: fixture replay on routes O, X and P, and route P properties.

mod common;

use ricemath_fluid_fittings::nozzle::{
    isa_1932_nozzle_coefficient, long_radius_nozzle_coefficient, nozzle_expansibility,
    venturi_nozzle_coefficient,
};
use ricemath_fluid_fittings::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 4] {
    [
        common::replay::<T, _>("isa_1932_nozzle_coefficient", |a| {
            isa_1932_nozzle_coefficient(a[0], a[1], a[2])
        })
        .counts(),
        common::replay::<T, _>("long_radius_nozzle_coefficient", |a| {
            long_radius_nozzle_coefficient(a[0], a[1], a[2])
        })
        .counts(),
        common::replay::<T, _>("venturi_nozzle_coefficient", |a| {
            venturi_nozzle_coefficient(a[0], a[1])
        })
        .counts(),
        common::replay::<T, _>("nozzle_expansibility", |a| {
            nozzle_expansibility(a[0], a[1], a[2], a[3], a[4])
        })
        .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(64, 16, 48), (63, 15, 48), (26, 11, 15), (90, 27, 54)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(64, 16, 48), (63, 15, 48), (26, 11, 15), (81, 27, 54)]
    );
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

/// Route P: at `beta = 0.5` the ISA 1932 and long radius coefficients rise with `Re_D`.
#[test]
fn coefficients_rise_with_reynolds_number() {
    let d = 1.0_f64;
    let d_o = 0.5_f64;
    let mut previous_isa = 0.0_f64;
    let mut previous_long = 0.0_f64;
    for (i, re_d) in [2.0e4_f64, 1.0e5, 1.0e6, 1.0e7].into_iter().enumerate() {
        let isa = isa_1932_nozzle_coefficient(d, d_o, re_d).unwrap();
        let long = long_radius_nozzle_coefficient(d, d_o, re_d).unwrap();
        if i > 0 {
            assert!(isa > previous_isa, "{re_d}: {isa} {previous_isa}");
            assert!(long > previous_long, "{re_d}: {long} {previous_long}");
        }
        previous_isa = isa;
        previous_long = long;
    }
}

/// Route P: the venturi nozzle coefficient depends only on the diameter ratio.
#[test]
fn venturi_coefficient_is_unchanged_by_a_scale() {
    let c = venturi_nozzle_coefficient(1.0_f64, 0.5).unwrap();
    let scaled = venturi_nozzle_coefficient(2.0_f64, 1.0).unwrap();
    assert_eq!(scaled.to_bits(), c.to_bits());
}

/// The input checks name `d_o` when `d_o >= d`, `kappa` when `kappa = 1`, and `p2` when `p2 > p1`.
#[test]
fn input_checks() {
    assert!(matches!(
        isa_1932_nozzle_coefficient(0.1_f64, 0.1, 1.0e5),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        long_radius_nozzle_coefficient(0.1_f64, 0.2, 1.0e5),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        venturi_nozzle_coefficient(1.0_f64, 1.0),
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
