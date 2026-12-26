//! Tests of the `_u` and `_propagate` forms of `valve` and `nozzle` (part 2).

use ricemath_fluid_fittings::Error;
use ricemath_fluid_fittings::nozzle::*;
use ricemath_fluid_fittings::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_fittings::valve::*;

/// Central difference of a plain function of N inputs, for checking the exact gradient.
fn fd<const N: usize>(f: &dyn Fn(&[f64; N]) -> Result<f64, Error>, x: &[f64; N]) -> [f64; N] {
    let mut g = [0.0; N];
    for i in 0..N {
        let h = 1e-6 * x[i].abs();
        let (mut a, mut b) = (*x, *x);
        a[i] += h;
        b[i] -= h;
        g[i] = (f(&a).unwrap() - f(&b).unwrap()) / (2.0 * h);
    }
    g
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1e-300)
}

fn check<const N: usize>(
    f: &dyn Fn(&[f64; N]) -> Result<f64, Error>,
    p: &dyn Fn(
        [f64; N],
        [f64; N],
    )
        -> Result<ricemath_fluid_fittings::uncertain::Propagated<f64, N>, UncertainError>,
    x: [f64; N],
) {
    let r = p(x, [0.0; N]).unwrap();
    assert_eq!(r.output.value.to_bits(), f(&x).unwrap().to_bits());
    assert_eq!(r.output.std_dev, 0.0);
    let g = fd(f, &x);
    for i in 0..N {
        assert!(
            close(r.gradient[i], g[i]),
            "input {i}: {} vs {}",
            r.gradient[i],
            g[i]
        );
    }
}

#[test]
fn valve_gradients_match_differences() {
    check(
        &|x| k_to_cv(x[0], x[1]),
        &|v, s| k_to_cv_propagate(v, s, None),
        [3.5, 0.05],
    );
    check(
        &|x| cv_to_k(x[0], x[1]),
        &|v, s| cv_to_k_propagate(v, s, None),
        [30.0, 0.05],
    );
}

#[test]
fn nozzle_gradients_match_differences() {
    for x in [
        [0.1, 0.05, 2.0e5, 1.5e5, 1.4],
        [0.1, 0.07, 2.0e5, 1.99e5, 1.3],
        [0.2, 0.05, 1.0e5, 0.5e5, 1.67],
    ] {
        check(
            &|x| nozzle_expansibility(x[0], x[1], x[2], x[3], x[4]),
            &|v, s| nozzle_expansibility_propagate(v, s, None),
            x,
        );
    }
}

#[test]
fn nozzle_expansibility_equal_pressures_has_the_limit_slope() {
    // The edge p2 = p1: the slope is the one-sided limit of the smooth formula.
    let at = |p2: f64| {
        nozzle_expansibility_propagate([0.1, 0.05, 2.0e5, p2, 1.4], [0.0; 5], None).unwrap()
    };
    let edge = at(2.0e5);
    let near = at(2.0e5 * (1.0 - 1e-5));
    assert_eq!(edge.output.value, 1.0);
    for i in 2..4 {
        assert!(
            close(edge.gradient[i], near.gradient[i])
                || (edge.gradient[i] - near.gradient[i]).abs() < 1e-4 * near.gradient[i].abs()
        );
    }
}

#[test]
fn uncertain_value_bits_and_propagation() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let r = k_to_cv_u(m(3.5_f64, 0.0), m(0.05, 0.0)).unwrap();
    assert_eq!(r.value.to_bits(), k_to_cv(3.5_f64, 0.05).unwrap().to_bits());
    assert_eq!(r.std_dev, 0.0);
    // One uncertain input: std_dev = |slope| * u.
    let r = k_to_cv_u(m(3.5_f64, 0.1), m(0.05, 0.0)).unwrap();
    let h = 1e-5_f64;
    let slope = (k_to_cv(3.5 + h, 0.05).unwrap() - k_to_cv(3.5 - h, 0.05).unwrap()) / (2.0 * h);
    assert!(close(r.std_dev, 0.1 * slope.abs()));
    // f32 forms round once at the end.
    let r32 = k_to_cv_u(
        Measured::new(3.5_f32, 0.1).unwrap(),
        Measured::new(0.05_f32, 0.0).unwrap(),
    )
    .unwrap();
    assert_eq!(
        r32.value.to_bits(),
        k_to_cv(3.5_f32, 0.05).unwrap().to_bits()
    );
}

#[test]
fn near_limit_names_the_input() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let r = cv_to_k_u(m(1.0_f64, 0.6), m(0.05, 0.0)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    assert_eq!(w.input, "cv");
    assert!(
        cv_to_k_u(m(10.0_f64, 0.5), m(0.05, 0.0))
            .unwrap()
            .warning
            .is_none()
    );
}

#[test]
fn errors_name_std_dev_and_input_range() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let e = cv_to_k_propagate([1.0_f64, 0.05], [f64::NAN, 0.0], None).unwrap_err();
    assert!(e.to_string().contains("std_dev"));
    let e = cv_to_k_propagate([-1.0_f64, 0.05], [0.0, 0.0], None).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    let e = k_to_cv_propagate([3.0_f64, 0.05], [0.1, 0.001], Some(&bad)).unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
}

#[test]
fn linked_inputs_use_the_correlation() {
    let corr = [[1.0, 1.0], [1.0, 1.0]];
    let (v, s) = ([3.5_f64, 0.05], [0.1, 0.001]);
    let a = k_to_cv_propagate(v, s, None).unwrap();
    let b = k_to_cv_propagate(v, s, Some(&corr)).unwrap();
    let lin = (a.gradient[0] * s[0] + a.gradient[1] * s[1]).abs();
    assert!(close(b.output.std_dev, lin));
}
