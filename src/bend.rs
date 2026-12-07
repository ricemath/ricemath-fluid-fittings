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
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; the correlation as recalled by the seed author, checked to 1e-12 against fluids 1.3.1 values; book not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/bend.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn bend_rounded<T: Float>(d: T, rc: T, angle: T, fd: T) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; the correlation as recalled by the seed author, checked to 1e-12 against fluids 1.3.1 values; book not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/bend.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn bend_miter<T: Float>(angle: T) -> Result<T, Error>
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
/// # See also
///
/// - [`bend_miter`]: miter bend correlation.
/// - [`pressure_drop`](crate::pressure_drop): convert pipe-based K to Pa.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; the correlation as recalled by the seed author, checked to 1e-12 against fluids 1.3.1 values; book not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/bend.yaml` for validation routes and the checked domain versus recalled validity ranges.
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
/// # See also
///
/// - [`bend_rounded`]: smooth bend with radius and friction.
/// - [`pressure_drop`](crate::pressure_drop): convert pipe-based K to Pa.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; the correlation as recalled by the seed author, checked to 1e-12 against fluids 1.3.1 values; book not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/bend.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn bend_miter<T: Float>(angle: T) -> Result<T, Error> {
    check_bend_angle(angle)?;
    let s = (angle * T::PI / T::from_f64(360.0)).sin();
    value(T::from_f64(0.42) * s + T::from_f64(2.56) * (s * s * s))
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
