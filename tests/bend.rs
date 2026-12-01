//! Tests of the rounded bend and the miter bend: the replay of every fixture row with the
//! routes O, X and P, and properties (the frictionless term, the angle, the radius ratio).

mod common;

use ricemath_fluid_fittings::bend::{bend_miter, bend_rounded};
use ricemath_fluid_fittings::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 2] {
    [
        common::replay::<T, _>("bend_rounded", |a| bend_rounded(a[0], a[1], a[2], a[3])).counts(),
        common::replay::<T, _>("bend_miter", |a| bend_miter(a[0])).counts(),
    ]
}

const COUNTS: [Counts; 2] = [(213, 21, 192), (16, 6, 10)];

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

/// Route P: the miter bend at 90 degrees is 1.2020815 within 1e-7 relative.
#[test]
fn miter_at_90() {
    let k = bend_miter(90.0_f64).unwrap();
    let want = 1.202_081_5_f64;
    let rel = (k - want).abs() / want.abs();
    assert!(rel <= 1e-7, "{k}");
}

/// Route P: with `fd = 0`, `bend_rounded` is `0.10 * sin(angle * pi / 360)`.
#[test]
fn rounded_frictionless() {
    let d = 1.0_f64;
    let rc = 1.5_f64;
    for angle in [30.0_f64, 90.0, 180.0] {
        let k = bend_rounded(d, rc, angle, 0.0).unwrap();
        let want = 0.10 * (angle * core::f64::consts::PI / 360.0).sin();
        assert!(close(k, want, 8.0), "{angle}: {k} {want}");
    }
}

/// Route P: both losses rise with the bend angle (rounded: `rc/d = 1.5`, `fd = 0.02`).
#[test]
fn rises_with_angle() {
    let angles = [10.0_f64, 45.0, 90.0, 135.0, 180.0];
    let mut prev_rounded = bend_rounded(1.0, 1.5, angles[0], 0.02).unwrap();
    let mut prev_miter = bend_miter(angles[0]).unwrap();
    for &angle in &angles[1..] {
        let rounded = bend_rounded(1.0, 1.5, angle, 0.02).unwrap();
        let miter = bend_miter(angle).unwrap();
        assert!(
            rounded > prev_rounded,
            "rounded {angle}: {prev_rounded} then {rounded}"
        );
        assert!(
            miter > prev_miter,
            "miter {angle}: {prev_miter} then {miter}"
        );
        prev_rounded = rounded;
        prev_miter = miter;
    }
}

/// Route P: only the ratio `rc / d` counts, so scaling both lengths keeps `K`.
#[test]
fn scale() {
    for (d, rc, angle, fd) in [
        (1.0_f64, 1.5, 90.0, 0.02),
        (0.5, 2.0, 45.0, 0.0),
        (1.0, 4.0, 180.0, 0.015),
    ] {
        let k = bend_rounded(d, rc, angle, fd).unwrap();
        let scaled = bend_rounded(2.0 * d, 2.0 * rc, angle, fd).unwrap();
        assert_eq!(scaled.to_bits(), k.to_bits(), "{d} {rc} {angle} {fd}");
    }
}

/// The input checks name the argument, in the order of the signature.
#[test]
fn input_checks() {
    assert!(matches!(
        bend_miter(0.0_f64),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        bend_miter(181.0_f64),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        bend_rounded(1.0_f64, 1.5, 0.0, 0.02),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        bend_rounded(1.0_f64, 1.5, 181.0, 0.02),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        bend_rounded(1.0_f64, 0.0, 90.0, 0.02),
        Err(Error::InvalidInput { name: "rc", .. })
    ));
    assert!(matches!(
        bend_rounded(1.0_f64, 1.5, 90.0, -0.01),
        Err(Error::InvalidInput { name: "fd", .. })
    ));
}
