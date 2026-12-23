//! Pipe bends: the smooth (rounded) bend and the miter bend.
//!
//! Status: implemented. Row `BENDS-ROUNDED-AND-MITER` writes this module and its test file
//! `tests/bend.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Each `K` is referred to the velocity in the
//! pipe. Angles are in degrees (the bend angle); lengths in any one unit; `fd` is the Darcy
//! friction factor that the caller gives.
//!
//! ```text
//! pub fn bend_rounded<T: Float>(d: T, rc: T, angle: T, fd: T) -> Result<T, Error>
//! pub fn bend_miter<T: Float>(angle: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/bend.yaml` | `bend_rounded`, `bend_miter` | `values.tsv bend_rounded`, `values.tsv bend_miter` |
//!
//! Input rules (checked first, in the order of the signature): `d` and `rc` finite and
//! `> 0` (`crate::error::check_positive`); `angle` finite and `0 < angle <= 180`; `fd` finite
//! and `>= 0`. A result that is not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals.
//!
//! ```text
//! bend_rounded:  r = rc / d;  a = angle * pi / 180;  s = sin(a / 2)
//!     K = fd a r + (0.10 + 2.4 fd) s + 6.6 fd (sqrt(s) + s) / r^(angle / 45)   (powf)
//!     (the exponent 4 a / pi is computed as angle / 45)
//! bend_miter:    s = sin(angle * pi / 360);  K = 0.42 s + 2.56 s^3   (s^3 = s * s * s)
//! ```

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;

/// `angle` in degrees is finite and in `(0, 180]`.
fn check_bend_angle<T: Float>(angle: T) -> Result<(), Error> {
    if angle.is_finite() && angle > T::ZERO && angle <= T::from_f64(180.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite, greater than 0 and at most 180",
        })
    }
}

/// Tells you the loss in a smooth bend. Use it to add an elbow or a curved pipe to a loss sum.
///
/// The loss coefficient of a smooth (rounded) bend, referred to the velocity in the pipe.
///
/// ```text
/// r = rc / d
/// a = angle * pi / 180
/// s = sin(a / 2)
/// K = fd * a * r + (0.10 + 2.4 * fd) * s + 6.6 * fd * (sqrt(s) + s) / r^(angle / 45)
/// ```
///
/// The exponent `angle / 45` is `4 a / pi` with fewer rounding steps. Lengths are in any one
/// unit; `angle` is in degrees; `fd` is the Darcy friction factor.
///
/// Checked first, in signature order: `d` and `rc` finite and greater than 0; `angle` finite
/// and `0 < angle <= 180`; `fd` finite and at least 0.
///
/// The stated validity range of the correlation is missing (the book was not read; see
/// `range_note` in `spec/bend.yaml`). It is documented and not checked (design point G4 of
/// `PLAN.md`).
///
/// # Usage
///
/// Use for a smooth bend; use [`bend_miter`] for a miter bend.
/// `d` (pipe diameter) and `rc` (bend radius) are finite and positive in one
/// length unit; `angle` is finite in `(0, 180]` degrees; dimensionless Darcy
/// factor `fd` is finite and nonnegative. K uses the pipe velocity.
/// PLAN.md recalls turbulent flow (Re above about `1e4`) and `rc/d >= 0.5`;
/// these validity limits are not checked and the book was not read.
/// Do not pass radians or a Fanning friction factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d`, then `rc`, then `angle`, then `fd`) when an argument fails
/// its rule; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::bend_rounded;
/// let k = bend_rounded(0.1_f64, 0.15, 90.0, 0.0).unwrap();
/// let expected = 0.10 * core::f64::consts::FRAC_1_SQRT_2;
/// assert!((k - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Use [`bend_miter`] for a corner made of cut pipes. Give the K to
/// [`pressure_drop`](crate::pressure_drop) to get the pressure loss. Method: see
/// [elbow](https://en.wikipedia.org/wiki/Elbow_%28piping%29).
///
/// # See also
///
/// - [`bend_miter`]: miter bend correlation.
/// - [`pressure_drop`](crate::pressure_drop): convert pipe-based K to Pa.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/bend.yaml` for validation routes and domain versus recalled validity ranges.
pub fn bend_rounded<T: Float>(d: T, rc: T, angle: T, fd: T) -> Result<T, Error> {
    check_positive("d", d)?;
    check_positive("rc", rc)?;
    check_bend_angle(angle)?;
    check_non_negative("fd", fd)?;
    let r = rc / d;
    let a = angle * T::PI / T::from_f64(180.0);
    let s = (a / T::from_f64(2.0)).sin();
    value(
        fd * a * r
            + (T::from_f64(0.10) + T::from_f64(2.4) * fd) * s
            + T::from_f64(6.6) * fd * (s.sqrt() + s) / r.powf(angle / T::from_f64(45.0)),
    )
}

/// Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined
/// together.
///
/// The loss coefficient of a miter bend, referred to the velocity in the pipe.
///
/// ```text
/// s = sin(angle * pi / 360)
/// K = 0.42 * s + 2.56 * (s * s * s)
/// ```
///
/// `angle` is in degrees. Checked first: `angle` is finite and `0 < angle <= 180`.
///
/// The stated validity range of the correlation is missing (the book was not read; see
/// `range_note` in `spec/bend.yaml`). It is documented and not checked (design point G4 of
/// `PLAN.md`).
///
/// # Usage
///
/// Use for a miter bend; use [`bend_rounded`] when the bend is smooth.
/// `angle` is finite in `(0, 180]` degrees; K is dimensionless and uses the
/// pipe velocity. PLAN.md recalls turbulent flow (Re above about `1e4`);
/// this validity limit is not checked and the book was not read.
/// Do not supply radians; zero angle is outside the checked domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`angle`) when `angle` is not finite or not in `(0, 180]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::bend_miter;
/// let k = bend_miter(90.0_f64).unwrap();
/// let s = core::f64::consts::FRAC_1_SQRT_2;
/// let expected = 0.42 * s + 2.56 * s * s * s;
/// assert!((k - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Use [`bend_rounded`] for a smooth bend. Give the K to
/// [`pressure_drop`](crate::pressure_drop). Method: see [miter
/// joint](https://en.wikipedia.org/wiki/Miter_joint).
///
/// # See also
///
/// - [`bend_rounded`]: smooth bend with radius and friction.
/// - [`pressure_drop`](crate::pressure_drop): convert pipe-based K to Pa.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/bend.yaml` for validation routes and domain versus recalled validity ranges.
pub fn bend_miter<T: Float>(angle: T) -> Result<T, Error> {
    check_bend_angle(angle)?;
    let s = (angle * T::PI / T::from_f64(360.0)).sin();
    value(T::from_f64(0.42) * s + T::from_f64(2.56) * (s * s * s))
}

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

#[cfg(test)]
mod tests {
    use super::check_bend_angle;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn angle_is_open_at_zero_and_closed_at_180() {
        assert_eq!(check_bend_angle(180.0_f64), Ok(()));
        assert_eq!(check_bend_angle(<f32 as Float>::from_f64(1.0)), Ok(()));
        assert!(matches!(
            check_bend_angle(0.0_f64),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
        assert!(matches!(
            check_bend_angle(<f32 as Float>::from_f64(181.0)),
            Err(Error::InvalidInput { name: "angle", .. })
        ));
        assert!(check_bend_angle(f64::NAN).is_err());
        assert!(check_bend_angle(f32::INFINITY).is_err());
    }
}
