//! Uncertain forms of the functions of `entrance`.

use crate::entrance::{
    entrance_angled, entrance_beveled, entrance_beveled_orifice, entrance_distance,
    entrance_rounded,
};
use crate::float::Float;
use crate::uncertain::dual::Dual;
use crate::uncertain::seam::{Seam, finish_seams, output};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, above, split};

/// The formula of `entrance_rounded` with derivatives; `mask` selects the branches.
fn eval_entrance_rounded(x: [f64; 2], mask: u8) -> Dual<2> {
    if mask & 1 != 0 {
        return Dual::k(0.03);
    }
    let [d, rc] = Dual::vars(&x);
    let one = Dual::<2>::k(1.0);
    let r = rc / d;
    let om = one - r;
    let s = om * 0.30 / (r.sqrt() + 1.0) + om * 0.70;
    let s2 = s * s;
    let l1 = s2 * s2 * 0.622;
    let lam = l1 + 1.0;
    (one - r * 0.569) * lam * lam * 0.0696 + l1 * l1
}

const SEAMS_ENTRANCE_ROUNDED: [Seam<2>; 1] = [Seam {
    name: "rc",
    q: |v| {
        let [d, rc] = *v;
        rc / d
    },
    c: 1.0,
    project: |x| {
        let [x0, _x1] = *x;
        [x0, x0]
    },
}];

/// # Usage
///
/// [`entrance_rounded`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_rounded_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = entrance_rounded_u(m(0.1, 0.001), m(0.02, 0.001)).unwrap();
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
pub fn entrance_rounded_u<T: Float>(
    d: Measured<T>,
    rc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, rc]);
    let [d, rc] = v;
    output(
        entrance_rounded_propagate(v, s, None),
        || entrance_rounded(d, rc),
        &s,
    )
}

/// # Usage
///
/// [`entrance_rounded`] with the full gradient `[dd, drc]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_rounded_propagate;
/// let p = entrance_rounded_propagate([0.1, 0.02], [0.0; 2], None).unwrap();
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
pub fn entrance_rounded_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [d, rc] = values;
    let limits = [above("d", 0.0), above("rc", 0.0)];
    finish_seams(
        entrance_rounded(d, rc),
        &values,
        &std_devs,
        corr,
        &limits,
        &SEAMS_ENTRANCE_ROUNDED,
        eval_entrance_rounded,
    )
}

/// The formula of `entrance_angled` with derivatives; `mask` selects the branches.
fn eval_entrance_angled(x: [f64; 1], _mask: u8) -> Dual<1> {
    let [angle] = Dual::vars(&x);
    let c = (angle * (core::f64::consts::PI / 180.0)).cos();
    c * (c * 0.20 + 0.30) + 0.57
}

/// # Usage
///
/// [`entrance_angled`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_angled_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = entrance_angled_u(m(45.0, 1.0)).unwrap();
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
pub fn entrance_angled_u<T: Float>(angle: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[angle]);
    let [angle] = v;
    output(
        entrance_angled_propagate(v, s, None),
        || entrance_angled(angle),
        &s,
    )
}

/// # Usage
///
/// [`entrance_angled`] with the full gradient `[dangle]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_angled_propagate;
/// let p = entrance_angled_propagate([45.0], [0.0; 1], None).unwrap();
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
pub fn entrance_angled_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [angle] = values;
    let mut limits = [above("angle", 0.0)];
    limits[0].hi = Some(90.0);
    finish_seams(
        entrance_angled(angle),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_entrance_angled,
    )
}

/// The formula of `entrance_beveled` with derivatives; `mask` selects the branches.
fn eval_entrance_beveled(x: [f64; 3], _mask: u8) -> Dual<3> {
    let [d, l, angle] = Dual::vars(&x);
    let one = Dual::<3>::k(1.0);
    let xr = l / d;
    let a = angle / 90.0;
    let cb = (one - a) * a.pow(one / (xr + 1.0));
    let expo = (one - xr.powf(0.25)) / 2.0;
    let l1 = (one - cb * xr.pow(expo) * 1.5) * 0.622;
    let lam = l1 + 1.0;
    (one - cb * xr) * lam * lam * 0.0696 + l1 * l1
}

/// # Usage
///
/// [`entrance_beveled`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_beveled_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = entrance_beveled_u(m(0.1, 0.001), m(0.02, 0.001), m(45.0, 1.0)).unwrap();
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
pub fn entrance_beveled_u<T: Float>(
    d: Measured<T>,
    l: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, l, angle]);
    let [d, l, angle] = v;
    output(
        entrance_beveled_propagate(v, s, None),
        || entrance_beveled(d, l, angle),
        &s,
    )
}

/// # Usage
///
/// [`entrance_beveled`] with the full gradient `[dd, dl, dangle]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_beveled_propagate;
/// let p = entrance_beveled_propagate([0.1, 0.02, 45.0], [0.0; 3], None).unwrap();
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
pub fn entrance_beveled_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, l, angle] = values;
    let mut limits = [above("d", 0.0), above("l", 0.0), above("angle", 0.0)];
    limits[2].hi = Some(90.0);
    finish_seams(
        entrance_beveled(d, l, angle),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_entrance_beveled,
    )
}

/// The formula of `entrance_beveled_orifice` with derivatives; `mask` selects the branches.
fn eval_entrance_beveled_orifice(x: [f64; 4], _mask: u8) -> Dual<4> {
    let [d, d_o, l, angle] = Dual::vars(&x);
    let one = Dual::<4>::k(1.0);
    let b = d_o / d;
    let t = l / d_o;
    let g = angle / 90.0;
    let cb = (one - g) * g.pow(one / (t + 1.0));
    let expo = (one - t.powf(0.25)) / 2.0;
    let lam = (one - cb * t.pow(expo)) * 0.622 + 1.0;
    let delta = lam - b * b;
    (one - cb * t) * lam * lam * 0.0696 + delta * delta
}

/// # Usage
///
/// [`entrance_beveled_orifice`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_beveled_orifice_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = entrance_beveled_orifice_u(m(0.1, 0.001), m(0.05, 0.001), m(0.02, 0.001), m(45.0, 1.0)).unwrap();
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
pub fn entrance_beveled_orifice_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    l: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, l, angle]);
    let [d, d_o, l, angle] = v;
    output(
        entrance_beveled_orifice_propagate(v, s, None),
        || entrance_beveled_orifice(d, d_o, l, angle),
        &s,
    )
}

/// # Usage
///
/// [`entrance_beveled_orifice`] with the full gradient `[dd, dd_o, dl, dangle]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_beveled_orifice_propagate;
/// let p = entrance_beveled_orifice_propagate([0.1, 0.05, 0.02, 45.0], [0.0; 4], None).unwrap();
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
pub fn entrance_beveled_orifice_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    corr: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [d, d_o, l, angle] = values;
    let mut limits = [
        above("d", 0.0),
        above("d_o", 0.0),
        above("l", 0.0),
        above("angle", 0.0),
    ];
    limits[0].lo = Some(d_o.to_f64());
    limits[1].hi = Some(d.to_f64());
    limits[3].hi = Some(90.0);
    finish_seams(
        entrance_beveled_orifice(d, d_o, l, angle),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_entrance_beveled_orifice,
    )
}

/// The formula of `entrance_distance` with derivatives; `mask` selects the branches.
fn eval_entrance_distance(x: [f64; 2], mask: u8) -> Dual<2> {
    if mask & 1 != 0 {
        return Dual::k(0.57);
    }
    let [d, t] = Dual::vars(&x);
    let r = t / d;
    Dual::k(1.12) + r * (Dual::k(-22.0) + r * (Dual::k(216.0) + r * 80.0))
}

const SEAMS_ENTRANCE_DISTANCE: [Seam<2>; 1] = [Seam {
    name: "t",
    q: |v| {
        let [d, t] = *v;
        t / d
    },
    c: 0.05,
    project: |x| {
        let [x0, _x1] = *x;
        [x0, x0 * 0.05]
    },
}];

/// # Usage
///
/// [`entrance_distance`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_distance_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = entrance_distance_u(m(0.1, 0.001), m(0.002, 0.0005)).unwrap();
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
pub fn entrance_distance_u<T: Float>(
    d: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, t]);
    let [d, t] = v;
    output(
        entrance_distance_propagate(v, s, None),
        || entrance_distance(d, t),
        &s,
    )
}

/// # Usage
///
/// [`entrance_distance`] with the full gradient `[dd, dt]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_distance_propagate;
/// let p = entrance_distance_propagate([0.1, 0.002], [0.0; 2], None).unwrap();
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
pub fn entrance_distance_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [d, t] = values;
    let limits = [above("d", 0.0), above("t", 0.0)];
    finish_seams(
        entrance_distance(d, t),
        &values,
        &std_devs,
        corr,
        &limits,
        &SEAMS_ENTRANCE_DISTANCE,
        eval_entrance_distance,
    )
}
