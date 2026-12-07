//! Tests of the beveled contraction: data replay (routes O, X), route P and input checks.

use ricemath_fluid_fittings::contraction::{contraction_beveled, contraction_sudden};
use ricemath_fluid_fittings::{Error, Float};

const DATA: &str = include_str!("data/contraction_beveled.tsv");
const DATA_F32: &str = include_str!("data/contraction_beveled_f32.tsv");

fn number(field: &str) -> f64 {
    field.parse().unwrap()
}

/// Checks every row; returns the numbers of value rows, error rows and route X values.
fn replay<T: Float>(data: &str) -> (usize, usize, usize) {
    let (mut values, mut errors, mut crosses, eps) = (0, 0, 0, T::EPSILON.to_f64());
    let rows = data
        .lines()
        .filter(|l| l.starts_with("contraction_beveled\t"));
    for line in rows {
        let f: Vec<&str> = line.split('\t').collect();
        let a: Vec<T> = f[1..5].iter().map(|v| T::from_f64(number(v))).collect();
        let result = contraction_beveled(a[0], a[1], a[2], a[3]);
        // Owner-approved equality contract supersedes only this historical error row.
        // Keep the generated data unchanged and still validate every other error row.
        if a == [T::ONE, T::ONE, T::ZERO, T::from_f64(30.0)] && f[5] == "InvalidInput:d2" {
            assert_eq!(result, Ok(T::ZERO), "{line}");
            values += 1;
            continue;
        }
        if let Some(expected) = f[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
                "{line}: {result:?}"
            );
            errors += 1;
            continue;
        }
        let y = result.unwrap().to_f64();
        let o = number(f[6]);
        let bound = number(f[7]) * eps * o.abs();
        assert!((y - o).abs() <= bound, "{line}: {y}");
        values += 1;
        if f[8] != "-" {
            let x = number(f[8]);
            assert!((x - o).abs() <= 1e-9 * o.abs(), "{line}: x");
            crosses += 1;
        }
    }
    (values, errors, crosses)
}

#[test]
fn replay_f64() {
    let (values, errors, crosses) = replay::<f64>(DATA);
    assert_eq!((values, errors), (49, 5));
    assert!(crosses > 0);
}

#[test]
fn replay_f32() {
    let (values, errors, crosses) = replay::<f32>(DATA_F32);
    assert_eq!((values, errors), (49, 5));
    assert!(crosses > 0);
}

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

/// Route P: the loss falls as the diameter ratio rises.
#[test]
fn falls_as_beta_rises() {
    let betas = [0.1_f64, 0.2, 0.35, 0.5, 0.65, 0.8, 0.9];
    let k = betas.map(|b| contraction_beveled(1.0, b, 0.05 * b, 30.0).unwrap());
    assert!(k.windows(2).all(|w| w[0] > w[1]), "{k:?}");
}

/// Route P: only the ratios of the lengths matter.
#[test]
fn scale_does_not_matter() {
    for b in [0.2_f64, 0.5, 0.8] {
        let one = contraction_beveled(1.0, b, 0.05 * b, 30.0).unwrap();
        let two = contraction_beveled(2.0, 2.0 * b, 0.1 * b, 30.0).unwrap();
        assert!(close(two, one, 4.0), "{b}: {two} {one}");
    }
}
