//! Tests of the pipe entrances and the pipe exit: replay of every fixture row (routes O, X
//! and P) and the property checks of the correlations.

mod common;

use ricemath_fluid_fittings::entrance::{
    entrance_angled, entrance_beveled, entrance_distance, entrance_rounded, entrance_sharp,
    exit_normal,
};
use ricemath_fluid_fittings::{Error, Float};

fn counts<T: Float>(name: &str, f: impl Fn(&[T]) -> Result<T, Error>) -> (usize, usize, usize) {
    common::replay::<T, _>(name, f).counts()
}

#[test]
fn replay_f64() {
    assert_eq!(
        counts::<f64>("entrance_sharp", |_| Ok(entrance_sharp::<f64>())),
        (1, 0, 1)
    );
    assert_eq!(
        counts::<f64>("entrance_rounded", |a| entrance_rounded(a[0], a[1])),
        (35, 9, 26)
    );
    assert_eq!(
        counts::<f64>("entrance_angled", |a| entrance_angled(a[0])),
        (14, 6, 8)
    );
    assert_eq!(
        counts::<f64>("entrance_beveled", |a| entrance_beveled(a[0], a[1], a[2])),
        (127, 15, 112)
    );
    assert_eq!(
        counts::<f64>("entrance_distance", |a| entrance_distance(a[0], a[1])),
        (29, 9, 20)
    );
    assert_eq!(
        counts::<f64>("exit_normal", |_| Ok(exit_normal::<f64>())),
        (1, 0, 1)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        counts::<f32>("entrance_sharp", |_| Ok(entrance_sharp::<f32>())),
        (1, 0, 1)
    );
    assert_eq!(
        counts::<f32>("entrance_rounded", |a| entrance_rounded(a[0], a[1])),
        (35, 9, 26)
    );
    assert_eq!(
        counts::<f32>("entrance_angled", |a| entrance_angled(a[0])),
        (14, 6, 8)
    );
    assert_eq!(
        counts::<f32>("entrance_beveled", |a| entrance_beveled(a[0], a[1], a[2])),
        (127, 15, 112)
    );
    assert_eq!(
        counts::<f32>("entrance_distance", |a| entrance_distance(a[0], a[1])),
        (29, 9, 20)
    );
    assert_eq!(
        counts::<f32>("exit_normal", |_| Ok(exit_normal::<f32>())),
        (1, 0, 1)
    );
}

/// `|a - b| <= k * eps * |b|`.
fn close(a: f64, b: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * b.abs()
}

fn named(result: Result<f64, Error>, name: &str) -> bool {
    matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name)
}

/// Route P: the two constants are the decimal literals, in both types.
#[test]
fn constants_are_exact() {
    assert_eq!(entrance_sharp::<f64>().to_bits(), 0.57_f64.to_bits());
    assert_eq!(entrance_sharp::<f32>().to_bits(), 0.57_f32.to_bits());
    assert_eq!(exit_normal::<f64>().to_bits(), 1.0_f64.to_bits());
    assert_eq!(exit_normal::<f32>().to_bits(), 1.0_f32.to_bits());
}

/// Route P: a zero radius or a zero bevel length is the sharp value to four digits.
#[test]
fn zero_radius_and_bevel_are_sharp() {
    for d in [0.05_f64, 1.0] {
        let rounded = entrance_rounded(d, 0.0).unwrap();
        assert!((rounded - 0.5700).abs() <= 1e-5, "{d} rounded {rounded}");
        for angle in [10.0_f64, 45.0, 80.0] {
            let beveled = entrance_beveled(d, 0.0, angle).unwrap();
            assert!(
                (beveled - 0.5700).abs() <= 1e-5,
                "{d} {angle} beveled {beveled}"
            );
        }
    }
}

/// Route P: a right-angled entrance is the sharp value, within 4 eps (relative).
#[test]
fn angled_right_angle_is_sharp() {
    let k = entrance_angled(90.0_f64).unwrap();
    assert!(close(k, 0.57, 4.0), "{k}");
}

/// Route P: rounding the lip lowers `K`, and `r > 1` is the constant 0.03.
#[test]
fn rounded_falls_then_holds() {
    let radii = [0.0_f64, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0];
    let mut previous = f64::INFINITY;
    for radius in radii {
        let k = entrance_rounded(1.0, radius).unwrap();
        assert!(k < previous, "{radius}: {k} not below {previous}");
        previous = k;
    }
    for radius in [1.5_f64, 3.0] {
        assert_eq!(
            entrance_rounded(1.0, radius).unwrap().to_bits(),
            0.03_f64.to_bits()
        );
    }
}

/// Route P: once the wall gap exceeds `0.05 d`, the loss is the sharp value.
#[test]
fn distance_above_the_gap_is_sharp() {
    for gap in [0.06_f64, 0.5, 2.0] {
        assert_eq!(
            entrance_distance(1.0, gap).unwrap().to_bits(),
            0.57_f64.to_bits()
        );
    }
    assert_eq!(
        entrance_distance(1.0_f64, 0.0).unwrap().to_bits(),
        1.12_f64.to_bits()
    );
    let at = entrance_distance(1.0_f64, 0.05).unwrap();
    assert!(close(at, 0.57, 16.0), "{at}");
    assert!(entrance_distance(1.0, 0.04).unwrap() > 0.57);
}

/// The branch is the computed ratio, so a scale of both lengths keeps `K`.
#[test]
fn ratios_are_scale_free() {
    assert_eq!(
        entrance_rounded(1.0_f64, 0.25).unwrap().to_bits(),
        entrance_rounded(4.0_f64, 1.0).unwrap().to_bits()
    );
    assert_eq!(
        entrance_beveled(1.0_f64, 0.25, 30.0).unwrap().to_bits(),
        entrance_beveled(4.0_f64, 1.0, 30.0).unwrap().to_bits()
    );
    assert_eq!(
        entrance_distance(1.0_f64, 0.25).unwrap().to_bits(),
        entrance_distance(4.0_f64, 1.0).unwrap().to_bits()
    );
}

/// `x = 0` uses `powf(0, 0.5) = 0` and stays finite, including a negative zero length.
#[test]
fn beveled_zero_length_is_finite() {
    for angle in [0.0_f64, 45.0, 90.0] {
        let k = entrance_beveled(1.0, 0.0, angle).unwrap();
        assert!(k.is_finite(), "{angle} {k}");
        assert!((k - 0.5700).abs() <= 1e-5, "{angle} {k}");
    }
    assert!(entrance_beveled(1.0, -0.0, 45.0).unwrap().is_finite());
    assert!(entrance_rounded(1.0, -0.0).is_ok());
    assert!(entrance_distance(1.0, -0.0).is_ok());
}

/// A bad rounded-entrance argument is `InvalidInput`, and `d` is named before `rc`.
#[test]
fn rejects_bad_rounded() {
    assert!(named(entrance_rounded(f64::NAN, 0.1), "d"));
    assert!(named(entrance_rounded(f64::INFINITY, 0.1), "d"));
    assert!(named(entrance_rounded(f64::NEG_INFINITY, -1.0), "d"));
    assert!(named(entrance_rounded(0.0, 0.1), "d"));
    assert!(named(entrance_rounded(-1.0, f64::NAN), "d"));
    assert!(named(entrance_rounded(1.0, f64::NAN), "rc"));
    assert!(named(entrance_rounded(1.0, f64::INFINITY), "rc"));
    assert!(named(entrance_rounded(1.0, f64::NEG_INFINITY), "rc"));
    assert!(named(entrance_rounded(1.0, -0.1), "rc"));
}

/// A bad angled-entrance argument is `InvalidInput` named `angle` (0 and 91 included).
#[test]
fn rejects_bad_angled() {
    assert!(named(entrance_angled(0.0), "angle"));
    assert!(named(entrance_angled(91.0), "angle"));
    assert!(named(entrance_angled(f64::NAN), "angle"));
    assert!(named(entrance_angled(f64::INFINITY), "angle"));
    assert!(named(entrance_angled(f64::NEG_INFINITY), "angle"));
    assert!(named(entrance_angled(-1.0), "angle"));
    assert!(entrance_angled(f64::MIN_POSITIVE).is_ok());
}

/// A bad beveled-entrance argument is `InvalidInput`, in the order `d`, `l`, `angle`.
#[test]
fn rejects_bad_beveled() {
    assert!(named(entrance_beveled(f64::NAN, -1.0, -1.0), "d"));
    assert!(named(entrance_beveled(0.0, 0.0, 95.0), "d"));
    assert!(named(entrance_beveled(f64::INFINITY, 0.1, 10.0), "d"));
    assert!(named(entrance_beveled(1.0, f64::NAN, 10.0), "l"));
    assert!(named(entrance_beveled(1.0, f64::INFINITY, 10.0), "l"));
    assert!(named(entrance_beveled(1.0, f64::NEG_INFINITY, -1.0), "l"));
    assert!(named(entrance_beveled(1.0, -0.1, 10.0), "l"));
    assert!(named(entrance_beveled(1.0, 0.1, -1.0), "angle"));
    assert!(named(entrance_beveled(1.0, 0.1, 95.0), "angle"));
    assert!(named(entrance_beveled(1.0, 0.1, f64::NAN), "angle"));
    assert!(named(entrance_beveled(1.0, 0.1, f64::INFINITY), "angle"));
    assert!(entrance_beveled(1.0, 0.0, 0.0).is_ok());
    assert!(entrance_beveled(1.0, 0.0, 90.0).is_ok());
}

/// A bad re-entrant entrance argument is `InvalidInput`, and `d` is named before `t`.
#[test]
fn rejects_bad_distance() {
    assert!(named(entrance_distance(f64::NAN, -1.0), "d"));
    assert!(named(entrance_distance(f64::INFINITY, 0.1), "d"));
    assert!(named(entrance_distance(0.0, 0.1), "d"));
    assert!(named(entrance_distance(-1.0, f64::NAN), "d"));
    assert!(named(entrance_distance(1.0, f64::NAN), "t"));
    assert!(named(entrance_distance(1.0, f64::NEG_INFINITY), "t"));
    assert!(named(entrance_distance(1.0, -1e-12), "t"));
}
