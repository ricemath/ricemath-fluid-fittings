//! Uncertain forms of the functions of `diffuser`.

use crate::diffuser::{diffuser_conical, diffuser_curved, diffuser_pipe_reducer};
use crate::float::Float;
use crate::uncertain::dual::Dual;
use crate::uncertain::seam::{Seam, finish_seams, output};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, above, split};

/// The formula of `diffuser_conical` with derivatives; `mask` selects the branches.
fn eval_diffuser_conical(x: [f64; 4], mask: u8) -> Dual<4> {
    let [d1, d2, angle, fd] = Dual::vars(&x);
    let one = Dual::<4>::k(1.0);
    let b = d1 / d2;
    let om2 = one - b * b;
    let e = om2 * om2;
    let h = angle * (core::f64::consts::PI / 360.0);
    let fr = fd * (one - b.powf(4.0)) / (h.sin() * 8.0);
    let b4 = b.powf(4.0);
    let high_beta = mask & 4 != 0;
    if mask & 2 != 0 {
        let root = ((angle - 60.0) / 120.0).sqrt();
        let g = if high_beta {
            Dual::k(1.205) - root * 0.20
        } else {
            Dual::k(1.205) - (Dual::k(0.0625) - b4) * 3.28 - b4 * b * b * root * 12.8
        };
        g * e
    } else if mask & 1 != 0 {
        let mut g = ((angle - 15.0) * (core::f64::consts::PI / 90.0))
            .sin()
            .sqrt()
            * 1.366
            - 0.170;
        if !high_beta {
            g = g - (Dual::k(0.0625) - b4) * ((angle - 20.0) / 40.0).sqrt() * 3.28;
        }
        g * e + fr
    } else {
        h.tan().powf(1.75) * e * 8.30 + fr
    }
}

const SEAMS_DIFFUSER_CONICAL: [Seam<4>; 3] = [
    Seam {
        name: "angle",
        q: |v| {
            let [_, _, a, _] = *v;
            a
        },
        c: 20.0,
        project: |x| {
            let [x0, x1, _x2, x3] = *x;
            [x0, x1, 20.0, x3]
        },
    },
    Seam {
        name: "angle",
        q: |v| {
            let [_, _, a, _] = *v;
            a
        },
        c: 60.0,
        project: |x| {
            let [x0, x1, _x2, x3] = *x;
            [x0, x1, 60.0, x3]
        },
    },
    Seam {
        name: "d1",
        q: |v| {
            let [d1, d2, _, _] = *v;
            d1 / d2
        },
        c: 0.5,
        project: |x| {
            let [_x0, x1, x2, x3] = *x;
            [x1 * 0.5, x1, x2, x3]
        },
    },
];

/// # Usage
///
/// [`diffuser_conical`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_conical_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = diffuser_conical_u(m(0.05, 0.001), m(0.1, 0.001), m(40.0, 1.0), m(0.02, 0.002)).unwrap();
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
pub fn diffuser_conical_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    angle: Measured<T>,
    fd: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2, angle, fd]);
    let [d1, d2, angle, fd] = v;
    output(
        diffuser_conical_propagate(v, s, None),
        || diffuser_conical(d1, d2, angle, fd),
        &s,
    )
}

/// # Usage
///
/// [`diffuser_conical`] with the full gradient `[dd1, dd2, dangle, dfd]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_conical_propagate;
/// let p = diffuser_conical_propagate([0.05, 0.1, 40.0, 0.02], [0.0; 4], None).unwrap();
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
pub fn diffuser_conical_propagate<T: Float>(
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
    limits[0].hi = Some(d2.to_f64());
    limits[1].lo = Some(d1.to_f64());
    limits[2].hi = Some(180.0);
    finish_seams(
        diffuser_conical(d1, d2, angle, fd),
        &values,
        &std_devs,
        corr,
        &limits,
        &SEAMS_DIFFUSER_CONICAL,
        eval_diffuser_conical,
    )
}

/// The formula of `diffuser_curved` with derivatives; `mask` selects the branches.
fn eval_diffuser_curved(x: [f64; 3], _mask: u8) -> Dual<3> {
    let [d1, d2, l] = Dual::vars(&x);
    let one = Dual::<3>::k(1.0);
    let b = d1 / d2;
    let t = l / d1;
    let t2 = t * t;
    let phi = Dual::k(1.01) - t * 0.624 + t2 * 0.30 - t2 * t * 0.074 + t2 * t2 * 0.0070;
    let om2 = one - b * b;
    phi * (Dual::k(1.43) - b * b * 1.3) * om2 * om2
}

/// # Usage
///
/// [`diffuser_curved`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_curved_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = diffuser_curved_u(m(0.05, 0.001), m(0.1, 0.001), m(0.1, 0.005)).unwrap();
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
pub fn diffuser_curved_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    l: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2, l]);
    let [d1, d2, l] = v;
    output(
        diffuser_curved_propagate(v, s, None),
        || diffuser_curved(d1, d2, l),
        &s,
    )
}

/// # Usage
///
/// [`diffuser_curved`] with the full gradient `[dd1, dd2, dl]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_curved_propagate;
/// let p = diffuser_curved_propagate([0.05, 0.1, 0.1], [0.0; 3], None).unwrap();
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
pub fn diffuser_curved_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d1, d2, l] = values;
    let mut limits = [above("d1", 0.0), above("d2", 0.0), above("l", 0.0)];
    limits[0].hi = Some(d2.to_f64());
    limits[1].lo = Some(d1.to_f64());
    finish_seams(
        diffuser_curved(d1, d2, l),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_diffuser_curved,
    )
}

/// The formula of `diffuser_pipe_reducer` with derivatives; `mask` selects the branches.
fn eval_diffuser_pipe_reducer(x: [f64; 5], _mask: u8) -> Dual<5> {
    let [d1, d2, l, fd1, fd2] = Dual::vars(&x);
    let one = Dual::<5>::k(1.0);
    let z = (d2 - d1) / (l * 1.2);
    let b = d1 / d2;
    let b2 = b * b;
    fd1 * l / d1 * 0.20
        + fd1 * l * 1.2 * (one + z * z).sqrt() / (d2 * 8.0)
        + fd2 * (l / d2) * b2 * b2 * 0.20
}

/// # Usage
///
/// [`diffuser_pipe_reducer`] with an uncertainty for each input, in the order of the plain function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_pipe_reducer_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = diffuser_pipe_reducer_u(m(0.05, 0.001), m(0.1, 0.001), m(0.2, 0.005), m(0.02, 0.002), m(0.02, 0.002)).unwrap();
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
pub fn diffuser_pipe_reducer_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
    l: Measured<T>,
    fd1: Measured<T>,
    fd2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2, l, fd1, fd2]);
    let [d1, d2, l, fd1, fd2] = v;
    output(
        diffuser_pipe_reducer_propagate(v, s, None),
        || diffuser_pipe_reducer(d1, d2, l, fd1, fd2),
        &s,
    )
}

/// # Usage
///
/// [`diffuser_pipe_reducer`] with the full gradient `[dd1, dd2, dl, dfd1, dfd2]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_pipe_reducer_propagate;
/// let p = diffuser_pipe_reducer_propagate([0.05, 0.1, 0.2, 0.02, 0.02], [0.0; 5], None).unwrap();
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
pub fn diffuser_pipe_reducer_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    corr: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [d1, d2, l, fd1, fd2] = values;
    let mut limits = [
        above("d1", 0.0),
        above("d2", 0.0),
        above("l", 0.0),
        above("fd1", 0.0),
        above("fd2", 0.0),
    ];
    limits[0].hi = Some(d2.to_f64());
    limits[1].lo = Some(d1.to_f64());
    finish_seams(
        diffuser_pipe_reducer(d1, d2, l, fd1, fd2),
        &values,
        &std_devs,
        corr,
        &limits,
        &[],
        eval_diffuser_pipe_reducer,
    )
}
