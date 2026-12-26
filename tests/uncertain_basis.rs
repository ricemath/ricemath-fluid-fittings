//! Tests of the `_u` forms of `basis` and `expansion`.
use ff::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_fittings as ff;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).expect("valid std_dev")
}

/// Central finite difference of a plain function (check only; the library uses exact derivatives).
fn fd(f: impl Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-6 * x.abs().max(1.0);
    (f(x + h) - f(x - h)) / (2.0 * h)
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    let r = ff::basis::change_k_basis_u(m(0.5, 0.0), m(0.1, 0.0), m(0.05, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ff::change_k_basis(0.5_f64, 0.1, 0.05).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    assert!(r.warning.is_none());
    let r = ff::expansion::expansion_sudden_u(m(0.3, 0.0), m(0.7, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ff::expansion_sudden(0.3_f64, 0.7).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let r = ff::basis::pressure_drop_u(
        Measured::exact(0.7_f32),
        Measured::exact(900.0),
        Measured::exact(-3.0),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        ff::pressure_drop(0.7_f32, 900.0, -3.0).unwrap().to_bits()
    );
}

#[test]
fn gradients_match_finite_differences() {
    let z = [0.0; 3];
    let p = ff::basis::change_k_basis_propagate([0.5, 0.1, 0.05], [0.0; 3], None).unwrap();
    let want = [
        fd(|x| ff::change_k_basis(x, 0.1, 0.05).unwrap(), 0.5),
        fd(|x| ff::change_k_basis(0.5, x, 0.05).unwrap(), 0.1),
        fd(|x| ff::change_k_basis(0.5, 0.1, x).unwrap(), 0.05),
    ];
    for (g, w) in p.gradient.iter().zip(want) {
        assert!((g - w).abs() <= 1e-6 * w.abs().max(1.0), "{g} {w}");
    }
    let _ = z;
    let p = ff::basis::pressure_drop_propagate([0.8, 998.0, 2.5], [0.0; 3], None).unwrap();
    let want = [
        fd(|x| ff::pressure_drop(x, 998.0, 2.5).unwrap(), 0.8),
        fd(|x| ff::pressure_drop(0.8, x, 2.5).unwrap(), 998.0),
        fd(|x| ff::pressure_drop(0.8, 998.0, x).unwrap(), 2.5),
    ];
    for (g, w) in p.gradient.iter().zip(want) {
        assert!((g - w).abs() <= 1e-6 * w.abs().max(1.0), "{g} {w}");
    }
    let p =
        ff::basis::k_from_pressure_drop_propagate([2000.0, 998.0, 2.5], [0.0; 3], None).unwrap();
    let want = [
        fd(|x| ff::k_from_pressure_drop(x, 998.0, 2.5).unwrap(), 2000.0),
        fd(|x| ff::k_from_pressure_drop(2000.0, x, 2.5).unwrap(), 998.0),
        fd(|x| ff::k_from_pressure_drop(2000.0, 998.0, x).unwrap(), 2.5),
    ];
    for (g, w) in p.gradient.iter().zip(want) {
        assert!((g - w).abs() <= 1e-6 * w.abs().max(1e-3), "{g} {w}");
    }
    let p = ff::expansion::expansion_sudden_propagate([0.3, 0.7], [0.0; 2], None).unwrap();
    let want = [
        fd(|x| ff::expansion_sudden(x, 0.7).unwrap(), 0.3),
        fd(|x| ff::expansion_sudden(0.3, x).unwrap(), 0.7),
    ];
    for (g, w) in p.gradient.iter().zip(want) {
        assert!((g - w).abs() <= 1e-6, "{g} {w}");
    }
}

#[test]
fn std_dev_uses_the_variance_formula_and_correlation() {
    let r = ff::basis::pressure_drop_u(m(1.0, 0.1), m(1000.0, 10.0), m(2.0, 0.05)).unwrap();
    let g = [1000.0 * 4.0 / 2.0, 1.0 * 4.0 / 2.0, 1.0 * 1000.0 * 2.0];
    let var = (g[0] * 0.1_f64).powi(2) + (g[1] * 10.0_f64).powi(2) + (g[2] * 0.05_f64).powi(2);
    assert!((r.std_dev - var.sqrt()).abs() < 1e-9 * var.sqrt());
    // Fully correlated d1, d2 of a basis change: the std_dev adds linearly.
    let c = [[1.0, 0.0, 0.0], [0.0, 1.0, 1.0], [0.0, 1.0, 1.0]];
    let p = ff::basis::change_k_basis_propagate([1.0_f64, 2.0, 1.0], [0.0, 0.01, 0.01], Some(&c))
        .unwrap();
    let want: f64 = (p.gradient[1] * 0.01 + p.gradient[2] * 0.01).abs();
    assert!((p.output.std_dev - want).abs() < 1e-12);
}

#[test]
fn bad_std_dev_and_bad_correlation() {
    assert_eq!(
        Measured::new(1.0_f64, -1.0).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { input: "" })
    );
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let e = ff::expansion::expansion_sudden_propagate([0.3, 0.7], [0.0, -1.0], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "d2" });
    let asym = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        ff::expansion::expansion_sudden_propagate([0.3, 0.7], [0.1; 2], Some(&asym)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let diag = [[2.0, 0.0], [0.0, 1.0]];
    assert!(matches!(
        ff::expansion::expansion_sudden_propagate([0.3, 0.7], [0.1; 2], Some(&diag)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let indef = [[1.0, 2.0], [2.0, 1.0]];
    assert!(matches!(
        ff::expansion::expansion_sudden_propagate([0.3, 0.7], [0.1; 2], Some(&indef)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let ok = [[1.0, 1.0], [1.0, 1.0]];
    assert!(ff::expansion::expansion_sudden_propagate([0.3, 0.7], [0.1; 2], Some(&ok)).is_ok());
}

#[test]
fn plain_errors_pass_through_and_near_limit_warns() {
    let e = ff::basis::change_k_basis_u(m(-1.0, 0.1), m(0.1, 0.0), m(0.05, 0.0)).unwrap_err();
    assert!(matches!(
        e,
        UncertainError::Plain(ff::Error::InvalidInput { name: "k1", .. })
    ));
    let r = ff::basis::change_k_basis_u(m(0.1, 0.06), m(0.1, 0.0), m(0.05, 0.0)).unwrap();
    let w = r.warning.expect("near limit");
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "k1"));
    assert_eq!(w.to_string(), "near_limit: k1");
    let r = ff::expansion::expansion_sudden_u(m(0.99, 0.01), m(1.0, 0.0)).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("d1"));
    // std_dev 0 never warns, even on the limit.
    let r = ff::expansion::expansion_sudden_u(m(1.0, 0.0), m(1.0, 0.0)).unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn f32_form_rounds_once() {
    let r = ff::expansion::expansion_sudden_u(
        Measured::new(0.3_f32, 0.01).unwrap(),
        Measured::new(0.7_f32, 0.01).unwrap(),
    )
    .unwrap();
    let d = ff::expansion::expansion_sudden_u(
        m(f64::from(0.3_f32), f64::from(0.01_f32)),
        m(f64::from(0.7_f32), f64::from(0.01_f32)),
    )
    .unwrap();
    assert!((f64::from(r.std_dev) - d.std_dev).abs() <= 1e-7 * d.std_dev);
}

#[test]
fn bend_gradients_match_finite_differences() {
    let v = [0.1, 0.25, 70.0, 0.02];
    let p = ff::bend::bend_rounded_propagate(v, [0.0; 4], None).unwrap();
    let f = |i: usize, x: f64| {
        let mut w = v;
        w[i] = x;
        ff::bend_rounded(w[0], w[1], w[2], w[3]).unwrap()
    };
    for i in 0..4 {
        let w = fd(|x| f(i, x), v[i]);
        assert!(
            (p.gradient[i] - w).abs() <= 1e-6 * w.abs().max(1e-3),
            "{i}: {} {w}",
            p.gradient[i]
        );
    }
    let p = ff::bend::bend_miter_propagate([60.0], [0.0], None).unwrap();
    let w = fd(|x| ff::bend_miter(x).unwrap(), 60.0);
    assert!((p.gradient[0] - w).abs() <= 1e-8);
    let r = ff::bend::bend_miter_u(m(179.0, 1.0)).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("angle"));
    assert_eq!(
        r.value.to_bits(),
        ff::bend_miter(179.0_f64).unwrap().to_bits()
    );
}
