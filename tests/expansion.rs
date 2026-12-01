//! Tests of the sudden expansion of the seed: the replay of every fixture row with the routes
//! O, X and P, and properties (limits, scale, the downstream basis).

mod common;

use ricemath_fluid_fittings::basis::change_k_basis;
use ricemath_fluid_fittings::expansion::expansion_sudden;
use ricemath_fluid_fittings::{Error, Float};

fn replay_one<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("expansion_sudden", |a| expansion_sudden(a[0], a[1])).counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (44, 11, 32));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (41, 11, 30));
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Route P: equal diameters give exactly 0; a tiny ratio gives nearly 1 (the exit loss).
#[test]
fn limits() {
    assert_eq!(expansion_sudden(0.2_f64, 0.2).unwrap().to_bits(), 0);
    assert_eq!(expansion_sudden(7.0_f32, 7.0).unwrap().to_bits(), 0);
    let k = expansion_sudden(1e-9_f64, 1.0).unwrap();
    assert!(close(k, 1.0, 4.0), "{k}");
}

/// Route P: only the ratio counts (a scale of both diameters keeps `K`).
#[test]
fn scale() {
    for (d1, d2) in [(0.3_f64, 0.7), (0.9, 1.0), (0.999_999, 1.0)] {
        let k = expansion_sudden(d1, d2).unwrap();
        assert!(close(expansion_sudden(8.0 * d1, 8.0 * d2).unwrap(), k, 0.0));
        assert!(close(
            expansion_sudden(d1 / 1024.0, d2 / 1024.0).unwrap(),
            k,
            0.0
        ));
    }
}

/// Route P: referred to the downstream velocity, `K2 = K1 (d2/d1)^4 = (1/beta^2 - 1)^2`.
#[test]
fn downstream_basis() {
    for (d1, d2) in [(0.5_f64, 1.0), (0.25, 1.0), (0.8, 1.0)] {
        let k2 = change_k_basis(expansion_sudden(d1, d2).unwrap(), d1, d2).unwrap();
        let b2 = (d1 / d2) * (d1 / d2);
        let want = (1.0 / b2 - 1.0) * (1.0 / b2 - 1.0);
        assert!(close(k2, want, 32.0), "{d1} {d2}: {k2} {want}");
    }
}

/// The input checks: `d1 > d2` names `d1`.
#[test]
fn input_checks() {
    assert!(matches!(
        expansion_sudden(2.0_f64, 1.0),
        Err(Error::InvalidInput { name: "d1", .. })
    ));
    assert!(matches!(
        expansion_sudden(1.0_f32, f32::NAN),
        Err(Error::InvalidInput { name: "d2", .. })
    ));
}
