//! Tests of the valve conversions of the seed: the replay of every fixture row with the
//! routes O, X and P, and properties (round trips, scaling, f32 against f64).

mod common;

use ricemath_fluid_fittings::valve::{cv_to_k, k_to_cv};
use ricemath_fluid_fittings::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 2] {
    [
        common::replay::<T, _>("k_to_cv", |a| k_to_cv(a[0], a[1])).counts(),
        common::replay::<T, _>("cv_to_k", |a| cv_to_k(a[0], a[1])).counts(),
    ]
}

const COUNTS: [Counts; 2] = [(66, 10, 0), (73, 10, 0)];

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

/// Route P: the round trip K -> Cv -> K.
#[test]
fn round_trips() {
    for d in [0.005_f64, 0.05, 0.1, 1.0] {
        for k in [0.01_f64, 0.5, 3.0, 400.0] {
            let cv = k_to_cv(k, d).unwrap();
            assert!(close(cv_to_k(cv, d).unwrap(), k, 16.0), "k={k} d={d}");
        }
    }
}

/// Route P: Cv grows with the square of the diameter and falls with the root of K.
#[test]
fn scaling() {
    let base = k_to_cv(2.0_f64, 0.1).unwrap();
    assert!(close(k_to_cv(2.0, 0.2).unwrap(), 4.0 * base, 8.0));
    assert!(close(k_to_cv(8.0, 0.1).unwrap(), 0.5 * base, 8.0));
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for (k, d) in [(0.25_f32, 0.05_f32), (1.5, 0.1), (30.0, 0.3)] {
        let pairs = [
            (
                k_to_cv(k, d).unwrap(),
                k_to_cv(f64::from(k), f64::from(d)).unwrap(),
            ),
            (
                cv_to_k(k, d).unwrap(),
                cv_to_k(f64::from(k), f64::from(d)).unwrap(),
            ),
        ];
        for (a, b) in pairs {
            let rel = (f64::from(a) - b).abs() / b.abs();
            assert!(rel < 16.0 * f64::from(f32::EPSILON), "k={k} d={d}: {a} {b}");
        }
    }
}

/// The input checks name the argument, in the order of the signature.
#[test]
fn input_checks() {
    assert!(matches!(
        k_to_cv(f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        cv_to_k(1.0_f32, 0.0),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        cv_to_k(f64::INFINITY, 0.1),
        Err(Error::InvalidInput { name: "cv", .. })
    ));
}
