//! Tests of sudden, rounded and conical contractions: replay of every fixture row (routes
//! O, X and P) and the property tests of the row.

mod common;

use ricemath_fluid_fittings::contraction::{
    contraction_conical, contraction_rounded, contraction_sudden,
};
use ricemath_fluid_fittings::{Error, Float};

fn replay_sudden<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("contraction_sudden", |a| contraction_sudden(a[0], a[1])).counts()
}

fn replay_rounded<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("contraction_rounded", |a| {
        contraction_rounded(a[0], a[1], a[2])
    })
    .counts()
}

fn replay_conical<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("contraction_conical", |a| {
        contraction_conical(a[0], a[1], a[2], a[3])
    })
    .counts()
}

#[test]
fn replay_sudden_f64() {
    assert_eq!(replay_sudden::<f64>(), (33, 11, 21));
}

#[test]
fn replay_sudden_f32() {
    assert_eq!(replay_sudden::<f32>(), (31, 11, 20));
}

#[test]
fn replay_rounded_f64() {
    assert_eq!(replay_rounded::<f64>(), (65, 16, 49));
}

#[test]
fn replay_rounded_f32() {
    assert_eq!(replay_rounded::<f32>(), (65, 16, 49));
}

#[test]
fn replay_conical_f64() {
    assert_eq!(replay_conical::<f64>(), (117, 21, 96));
}

#[test]
fn replay_conical_f32() {
    assert_eq!(replay_conical::<f32>(), (117, 21, 96));
}

/// Relative bound: `|a - b| <= k * eps * |b|`.
fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Route P: equal diameters give exactly 0 (`contraction_conical` for any `fd`).
#[test]
fn equal_diameters_are_zero() {
    assert_eq!(contraction_sudden(1.0_f64, 1.0).unwrap().to_bits(), 0);
    assert_eq!(contraction_rounded(2.5_f64, 2.5, 0.0).unwrap().to_bits(), 0);
    assert_eq!(contraction_rounded(2.5_f64, 2.5, 2.5).unwrap().to_bits(), 0);
    for fd in [0.0_f64, 0.02, 1.0, 100.0] {
        assert_eq!(
            contraction_conical(1.0, 1.0, 30.0, fd).unwrap().to_bits(),
            0
        );
        assert_eq!(
            contraction_conical(0.4, 0.4, 180.0, fd).unwrap().to_bits(),
            0
        );
    }
}

/// Route P: a very small outlet diameter is the sharp entrance, 0.570.
#[test]
fn sharp_entrance_limit() {
    let k = contraction_sudden(1.0_f64, 1e-6).unwrap();
    assert!((k - 0.5700).abs() < 1e-5, "{k}");
}

/// Route P: a sharp rounded lip and a 180 degree cone with no friction match the sudden loss.
#[test]
fn rounded_and_conical_match_sudden() {
    for beta in [0.2_f64, 0.5, 0.9] {
        let sudden = contraction_sudden(1.0, beta).unwrap();
        let rounded = contraction_rounded(1.0, beta, 0.0).unwrap();
        let conical = contraction_conical(1.0, beta, 180.0, 0.0).unwrap();
        assert!(close(rounded, sudden, 16.0), "{beta}: {rounded} {sudden}");
        assert!(close(conical, sudden, 16.0), "{beta}: {conical} {sudden}");
    }
}

/// Route P: the sudden loss falls as the diameter ratio rises.
#[test]
fn sudden_falls_as_beta_rises() {
    let betas = [0.1_f64, 0.3, 0.5, 0.7, 0.9, 0.99];
    let mut previous = contraction_sudden(1.0, betas[0]).unwrap();
    for beta in betas.iter().skip(1).copied() {
        let k = contraction_sudden(1.0, beta).unwrap();
        assert!(previous > k, "{beta}: {previous} then {k}");
        previous = k;
    }
}

/// Route P: `d2 > d1` names `d2`, `rc / d2 > 1` names `rc`, angle 0 or 181 names `angle`.
#[test]
fn input_checks() {
    assert!(matches!(
        contraction_sudden(1.0_f64, 2.0),
        Err(Error::InvalidInput { name: "d2", .. })
    ));
    assert!(matches!(
        contraction_rounded(1.0, 2.0, 0.0),
        Err(Error::InvalidInput { name: "d2", .. })
    ));
    assert!(matches!(
        contraction_conical(1.0, 2.0, 30.0, 0.0),
        Err(Error::InvalidInput { name: "d2", .. })
    ));
    assert!(matches!(
        contraction_rounded(1.0, 0.5, 0.75),
        Err(Error::InvalidInput { name: "rc", .. })
    ));
    assert!(matches!(
        contraction_conical(1.0, 0.5, 0.0, 0.02),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        contraction_conical(1.0, 0.5, 181.0, 0.02),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
}
