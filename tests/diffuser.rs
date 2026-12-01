//! Tests of the conical diffuser: the replay of every fixture row with the routes O, X and P,
//! and properties (equal diameters, the sudden-expansion limit, monotonicity, input checks).

mod common;

use ricemath_fluid_fittings::diffuser::diffuser_conical;
use ricemath_fluid_fittings::expansion::expansion_sudden;
use ricemath_fluid_fittings::{Error, Float};

fn replay_one<T: Float>() -> (usize, usize, usize) {
    common::replay::<T, _>("diffuser_conical", |a| {
        diffuser_conical(a[0], a[1], a[2], a[3])
    })
    .counts()
}

#[test]
fn replay_f64() {
    assert_eq!(replay_one::<f64>(), (219, 21, 198));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_one::<f32>(), (197, 21, 176));
}

fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

/// Route P: equal diameters give exactly 0 (every branch, with and without friction).
#[test]
fn equal_diameters() {
    for angle in [5.0_f64, 30.0, 90.0] {
        for fd in [0.0_f64, 0.02] {
            let k = diffuser_conical(0.4, 0.4, angle, fd).unwrap();
            assert_eq!(k.to_bits(), 0, "angle={angle} fd={fd} bits={}", k.to_bits());
        }
    }
}

/// Route P: 180 degrees is 1.005 times the sudden expansion when `d1/d2 >= 0.5`.
#[test]
fn sudden_limit() {
    for ratio in [0.5_f64, 0.7, 0.9] {
        for fd in [0.0_f64, 0.02] {
            let sudden = expansion_sudden(ratio, 1.0).unwrap();
            let k = diffuser_conical(ratio, 1.0, 180.0, fd).unwrap();
            assert!(
                close(k, 1.005 * sudden, 16.0),
                "ratio={ratio} fd={fd}: {k} vs {}",
                1.005 * sudden
            );
        }
    }
}

/// Route P: at 10 degrees and `fd` 0, `K` falls as `d1/d2` rises.
#[test]
fn falls_with_ratio() {
    let mut prev = f64::INFINITY;
    for ratio in [0.2_f64, 0.4, 0.6, 0.8, 0.95] {
        let k = diffuser_conical(ratio, 1.0, 10.0, 0.0).unwrap();
        assert!(k < prev, "ratio={ratio}: {k} is not below {prev}");
        prev = k;
    }
}

/// Route P: `d1 > d2` names `d1`; angle 0 or 181 names `angle`; a negative `fd` names `fd`.
#[test]
fn input_checks() {
    assert!(matches!(
        diffuser_conical(2.0_f64, 1.0, 30.0, 0.0),
        Err(Error::InvalidInput { name: "d1", .. })
    ));
    assert!(matches!(
        diffuser_conical(0.5, 1.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        diffuser_conical(0.5, 1.0, 181.0, 0.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        diffuser_conical(0.5, 1.0, 30.0, -0.01),
        Err(Error::InvalidInput { name: "fd", .. })
    ));
}
