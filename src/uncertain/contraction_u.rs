//! Uncertain forms of the functions of `contraction`.

use crate::contraction::{
    contraction_beveled, contraction_conical, contraction_rounded, contraction_sudden,
};
use crate::float::Float;
use crate::uncertain::dual::Dual;
use crate::uncertain::seam::{Seam, finish_seams, output};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, above, split};

/// `1 - b^5` and `m = 0.215 (1 - b^2) + 0.785 (1 - b^5)` with their derivatives.
fn poly_m<const N: usize>(b: Dual<N>) -> (Dual<N>, Dual<N>) {
    let one = Dual::<N>::k(1.0);
    let om2 = one - b * b;
    let om5 = one - b.powf(5.0);
    (om2 * 0.215 + om5 * 0.785, om5)
}

/// The formula of `contraction_sudden` with derivatives; `mask` selects the branches.
fn eval_contraction_sudden(x: [f64; 2], _mask: u8) -> Dual<2> {
    let [d1, d2] = Dual::vars(&x);
    let (m, om5) = poly_m(d2 / d1);
    let l1 = m * 0.622;
    let lam = l1 + 1.0;
    om5 * lam * lam * 0.0696 + l1 * l1
}

/// # Usage
///
/// [`contraction_sudden`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_sudden_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = contraction_sudden_u(m(0.1, 0.001), m(0.05, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], or
/// [`UncertainError::Unavailable`] when a jump of the formula is within 2 standard
/// deviations or the slope is not finite.
pub fn contraction_sudden_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2]);
    let [d1, d2] = v;
    output(
        contraction_sudden_propagate(v, s, None),
        || contraction_sudden(d1, d2),
        &s,
    )
}

/// # Usage
///
/// [`contraction_sudden`] with the full gradient `[dd1, dd2]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_sudden_propagate;
/// let p = contraction_sudden_propagate([0.1, 0.05], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`]
/// or [`UncertainError::Unavailable`].
pub fn contraction_sudden_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [d1, d2] = values;
    let mut limits = [above("d1", 0.0), above("d2", 0.0)];
    limits[0].lo = Some(d2.to_f64());
    limits[1].hi = Some(d1.to_f64());
    finish_seams(
        contraction_sudden(d1, d2),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_contraction_sudden,
    )
}

/// The formula of `contraction_rounded` with derivatives; `mask` selects the branches.
fn eval_contraction_rounded(x: [f64; 3], _mask: u8) -> Dual<3> {
    let [d1, d2, rc] = Dual::vars(&x);
    let one = Dual::<3>::k(1.0);
    let b = d2 / d1;
    let (m, om5) = poly_m(b);
    let r = rc / d2;
    let q = (one - r) / (r.sqrt() + 1.0);
    let s = q * 0.30 + (one - r) * 0.70;
    let s2 = s * s;
    let l1 = s2 * s2 * m * 0.622;
    let w = (one - b) + b * q;
    let lam = l1 + 1.0;
    w * (one - r * 0.569) * om5 * lam * lam * 0.0696 + l1 * l1
}

/// # Usage
///
/// [`contraction_rounded`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_rounded_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = contraction_rounded_u(m(0.1, 0.001), m(0.05, 0.001), m(0.01, 0.0005)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], or
/// [`UncertainError::Unavailable`] when a jump of the formula is within 2 standard
/// deviations or the slope is not finite.
pub fn contraction_rounded_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    rc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2, rc]);
    let [d1, d2, rc] = v;
    output(
        contraction_rounded_propagate(v, s, None),
        || contraction_rounded(d1, d2, rc),
        &s,
    )
}

/// # Usage
///
/// [`contraction_rounded`] with the full gradient `[dd1, dd2, drc]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_rounded_propagate;
/// let p = contraction_rounded_propagate([0.1, 0.05, 0.01], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`]
/// or [`UncertainError::Unavailable`].
pub fn contraction_rounded_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d1, d2, rc] = values;
    let mut limits = [above("d1", 0.0), above("d2", 0.0), above("rc", 0.0)];
    limits[0].lo = Some(d2.to_f64());
    limits[1].hi = Some(d1.to_f64());
    limits[2].hi = Some(d2.to_f64());
    finish_seams(
        contraction_rounded(d1, d2, rc),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_contraction_rounded,
    )
}

/// The formula of `contraction_conical` with derivatives; `mask` selects the branches.
fn eval_contraction_conical(x: [f64; 4], _mask: u8) -> Dual<4> {
    let [d1, d2, angle, fd] = Dual::vars(&x);
    let one = Dual::<4>::k(1.0);
    let b = d2 / d1;
    let (m, om5) = poly_m(b);
    let sh = (angle * (core::f64::consts::PI / 360.0)).sin();
    let l1 = (angle / 180.0).powf(0.8) * m * 0.622;
    let lam = l1 + 1.0;
    sh * om5 * lam * lam * 0.0696 + l1 * l1 + fd * (one - b.powf(4.0)) / (sh * 8.0)
}

/// # Usage
///
/// [`contraction_conical`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_conical_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = contraction_conical_u(m(0.1, 0.001), m(0.05, 0.001), m(60.0, 1.0), m(0.02, 0.002)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], or
/// [`UncertainError::Unavailable`] when a jump of the formula is within 2 standard
/// deviations or the slope is not finite.
pub fn contraction_conical_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    angle: Measured<T>,
    fd: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2, angle, fd]);
    let [d1, d2, angle, fd] = v;
    output(
        contraction_conical_propagate(v, s, None),
        || contraction_conical(d1, d2, angle, fd),
        &s,
    )
}

/// # Usage
///
/// [`contraction_conical`] with the full gradient `[dd1, dd2, dangle, dfd]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_conical_propagate;
/// let p = contraction_conical_propagate([0.1, 0.05, 60.0, 0.02], [0.0; 4], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`]
/// or [`UncertainError::Unavailable`].
pub fn contraction_conical_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    corr: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [d1, d2, angle, fd] = values;
    let mut limits = [
        above("d1", 0.0),
        above("d2", 0.0),
        above("angle", 0.0),
        above("fd", 0.0),
    ];
    limits[0].lo = Some(d2.to_f64());
    limits[1].hi = Some(d1.to_f64());
    limits[2].hi = Some(180.0);
    finish_seams(
        contraction_conical(d1, d2, angle, fd),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_contraction_conical,
    )
}

/// The formula of `contraction_beveled` with derivatives; `mask` selects the branches.
fn eval_contraction_beveled(x: [f64; 4], mask: u8) -> Dual<4> {
    if mask & 1 == 0 {
        return Dual::k(0.0);
    }
    let [d1, d2, l, angle] = Dual::vars(&x);
    let one = Dual::<4>::k(1.0);
    let b = d2 / d1;
    let (m, om5) = poly_m(b);
    let half = angle * (core::f64::consts::PI / 360.0);
    let cb = (l / d2) * 2.0 * b * half.tan() / (one - b);
    let power = (angle / 180.0).powf(0.8);
    let l1 = (one + cb * (power - one)) * m * 0.622;
    let lead = (one + cb * (half.sin() - one)) * 0.0696;
    let lam = l1 + 1.0;
    lead * om5 * lam * lam + l1 * l1
}

const SEAMS_CONTRACTION_BEVELED: [Seam<4>; 1] = [Seam {
    name: "d2",
    q: |v| {
        let [d1, d2, _, _] = *v;
        -(d2 / d1)
    },
    c: -1.0,
    project: |x| {
        let [x0, _x1, x2, x3] = *x;
        [x0, x0 * (1.0 - 1e-6), x2, x3]
    },
}];

/// # Usage
///
/// [`contraction_beveled`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_beveled_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = contraction_beveled_u(m(0.1, 0.001), m(0.05, 0.001), m(0.02, 0.001), m(45.0, 1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], or
/// [`UncertainError::Unavailable`] when a jump of the formula is within 2 standard
/// deviations or the slope is not finite.
pub fn contraction_beveled_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    l: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2, l, angle]);
    let [d1, d2, l, angle] = v;
    output(
        contraction_beveled_propagate(v, s, None),
        || contraction_beveled(d1, d2, l, angle),
        &s,
    )
}

/// # Usage
///
/// [`contraction_beveled`] with the full gradient `[dd1, dd2, dl, dangle]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::contraction_beveled_propagate;
/// let p = contraction_beveled_propagate([0.1, 0.05, 0.02, 45.0], [0.0; 4], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`]
/// or [`UncertainError::Unavailable`].
pub fn contraction_beveled_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    corr: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [d1, d2, l, angle] = values;
    let mut limits = [
        above("d1", 0.0),
        above("d2", 0.0),
        above("l", 0.0),
        above("angle", 0.0),
    ];
    limits[0].lo = Some(d2.to_f64());
    limits[1].hi = Some(d1.to_f64());
    limits[3].hi = Some(180.0);
    finish_seams(
        contraction_beveled(d1, d2, l, angle),
        &values,
        &std_devs,
        corr,
        &limits,
        &SEAMS_CONTRACTION_BEVELED,
        eval_contraction_beveled,
    )
}
