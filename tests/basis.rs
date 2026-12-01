//! Tests of the basis functions of the seed: the replay of every fixture row with the routes
//! O, X and P, and properties (the basis change and the pressure drop agree).

mod common;

use ricemath_fluid_fittings::basis::{change_k_basis, k_from_pressure_drop, pressure_drop};
use ricemath_fluid_fittings::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 3] {
    [
        common::replay::<T, _>("change_k_basis", |a| change_k_basis(a[0], a[1], a[2])).counts(),
        common::replay::<T, _>("pressure_drop", |a| pressure_drop(a[0], a[1], a[2])).counts(),
        common::replay::<T, _>("k_from_pressure_drop", |a| {
            k_from_pressure_drop(a[0], a[1], a[2])
        })
        .counts(),
    ]
}

const COUNTS: [Counts; 3] = [(62, 14, 48), (36, 12, 24), (32, 14, 0)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Route P: the same pressure drop from `K1` at the velocity in `d1` and from `K2` at the
/// velocity in `d2` (same volume flow: `v2 = v1 (d1 / d2)^2`).
#[test]
fn basis_change_keeps_the_pressure_drop() {
    for (k1, d1, d2) in [(0.5_f64, 0.1, 0.05), (2.0, 0.025, 0.3), (12.0, 1.0, 1.25)] {
        let v1 = 2.5_f64;
        let v2 = v1 * (d1 / d2) * (d1 / d2);
        let k2 = change_k_basis(k1, d1, d2).unwrap();
        let dp1 = pressure_drop(k1, 998.0, v1).unwrap();
        let dp2 = pressure_drop(k2, 998.0, v2).unwrap();
        assert!(close(dp2, dp1, 16.0), "{k1} {d1} {d2}");
        let back = change_k_basis(k2, d2, d1).unwrap();
        assert!(close(back, k1, 16.0), "{k1} {d1} {d2}");
    }
}

/// Route P: `k_from_pressure_drop` inverts `pressure_drop`.
#[test]
fn inverse() {
    for (k, rho, v) in [(0.3_f64, 1.2, 15.0), (4.0, 998.2, -0.4), (1e-3, 850.0, 3.0)] {
        let dp = pressure_drop(k, rho, v).unwrap();
        assert!(close(k_from_pressure_drop(dp, rho, v).unwrap(), k, 8.0));
    }
    assert!(matches!(
        k_from_pressure_drop(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(
        pressure_drop(-1.0_f32, 1.0, 1.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}
