//! Uncertain forms of the functions of `bend`.

use crate::bend::{bend_miter, bend_rounded};
use crate::float::Float;

use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, above, finish, split};

/// The limit of a bend angle: more than 0 and at most 180 degrees.
fn angle_limit() -> crate::uncertain::Limit {
    let mut l = above("angle", 0.0);
    l.hi = Some(180.0);
    l
}

/// # Usage
///
/// [`bend_rounded`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::bend::bend_rounded_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = bend_rounded_u(m(0.1_f64, 0.001), m(0.2, 0.002), m(90.0, 1.0), m(0.02, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn bend_rounded_u<T: Float>(
    d: Measured<T>,
    rc: Measured<T>,
    angle: Measured<T>,
    fd: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, rc, angle, fd]);
    bend_rounded_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`bend_rounded`] with the full gradient `[dd, drc, dangle, dfd]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::bend::bend_rounded_propagate;
/// let p = bend_rounded_propagate([0.1_f64, 0.2, 90.0, 0.02], [0.0; 4], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn bend_rounded_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    corr: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [d, rc, angle, fd] = values;
    finish(
        bend_rounded(d, rc, angle, fd),
        &values,
        &std_devs,
        corr,
        &[
            above("d", 0.0),
            above("rc", 0.0),
            angle_limit(),
            above("fd", 0.0),
        ],
        |x| {
            let [d, rc, th, fd] = *x;
            let k = core::f64::consts::PI / 180.0;
            let r = rc / d;
            let a = th * k;
            let s = libm::sin(a / 2.0);
            let p = th / 45.0;
            let rp = libm::pow(r, -p);
            let t3 = 6.6 * fd * (libm::sqrt(s) + s) * rp;
            let ds = libm::cos(a / 2.0) * 0.5 * k;
            let d_fd = a * r + 2.4 * s + 6.6 * (libm::sqrt(s) + s) * rp;
            let d_th = fd * r * k
                + (0.10 + 2.4 * fd) * ds
                + 6.6
                    * fd
                    * ((0.5 / libm::sqrt(s) + 1.0) * ds * rp
                        - (libm::sqrt(s) + s) * rp * libm::log(r) / 45.0);
            let d_r = fd * a - t3 * p / r;
            [-d_r * rc / (d * d), d_r / d, d_th, d_fd]
        },
    )
}

/// # Usage
///
/// [`bend_miter`] with an uncertainty for the angle.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::bend::bend_miter_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let r = bend_miter_u(Measured::new(90.0_f64, 1.0).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn bend_miter_u<T: Float>(angle: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[angle]);
    bend_miter_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`bend_miter`] with the gradient `[dangle]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::bend::bend_miter_propagate;
/// let p = bend_miter_propagate([90.0_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn bend_miter_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [angle] = values;
    finish(
        bend_miter(angle),
        &values,
        &std_devs,
        corr,
        &[angle_limit()],
        |x| {
            let [th] = *x;
            let k = core::f64::consts::PI / 360.0;
            let s = libm::sin(th * k);
            [(0.42 + 7.68 * s * s) * libm::cos(th * k) * k]
        },
    )
}
