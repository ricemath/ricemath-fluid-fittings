//! Tests of the beveled contraction: route P properties and input checks.

use ricemath_fluid_fittings::Error;
use ricemath_fluid_fittings::contraction::{contraction_beveled, contraction_sudden};

/// Relative bound: `|a - b| <= k * eps * |b|`.
fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Route P: a bevel of zero length is the sudden contraction.
#[test]
fn zero_length_is_sudden() {
    for beta in [0.2_f64, 0.5, 0.8, 1.0 - libm::ldexp(1.0, -20)] {
        let sudden = contraction_sudden(1.0, beta).unwrap();
        for angle in [10.0, 90.0, 170.0] {
            let k = contraction_beveled(1.0, beta, 0.0, angle).unwrap();
            assert!(close(k, sudden, 8.0), "{beta} {angle}: {k} {sudden}");
        }
    }
}

/// Route P: only the ratios of the lengths matter.
#[test]
fn scale_does_not_matter() {
    for beta in [0.2_f64, 0.5, 0.8] {
        let one = contraction_beveled(1.0, beta, 0.05 * beta, 30.0).unwrap();
        let two = contraction_beveled(2.0, 2.0 * beta, 0.1 * beta, 30.0).unwrap();
        assert!(close(two, one, 4.0), "{beta}: {two} {one}");
    }
}

/// Route P: the loss falls as the diameter ratio rises.
#[test]
fn falls_as_beta_rises() {
    let mut previous = f64::INFINITY;
    for beta in [0.1_f64, 0.2, 0.35, 0.5, 0.65, 0.8, 0.9] {
        let k = contraction_beveled(1.0, beta, 0.05 * beta, 30.0).unwrap();
        assert!(previous > k, "{beta}: {previous} then {k}");
        previous = k;
    }
}

/// Each bad argument is named, in the order of the signature.
#[test]
fn input_checks() {
    let cases = [
        ([1.0_f64, 2.0, 0.0, 30.0], "d2"),
        ([1.0, 1.0, 0.0, 30.0], "d2"),
        ([1.0, 0.0, 0.0, 30.0], "d2"),
        ([f64::NAN, 0.5, 0.0, 30.0], "d1"),
        ([1.0, 0.5, -0.1, 30.0], "l"),
        ([1.0, 0.5, f64::INFINITY, 30.0], "l"),
        ([1.0, 0.5, 0.0, 0.0], "angle"),
        ([1.0, 0.5, 0.0, 180.0], "angle"),
        ([1.0, 0.5, 0.0, f64::NAN], "angle"),
    ];
    for (a, expected) in cases {
        let result = contraction_beveled(a[0], a[1], a[2], a[3]);
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
            "{a:?}: {result:?}"
        );
    }
}
