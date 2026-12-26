//! The conical diffuser (gradual expansion) from the diameter `d1` to the larger diameter
//! `d2`.
//!
//! Status: implemented. Row `CONICAL-DIFFUSER` writes this module and its test file
//! `tests/diffuser.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes). `K` is referred to the velocity in the small
//! diameter `d1`. The angle is in degrees (the full cone angle); lengths in any one unit;
//! `fd` is the Darcy friction factor that the caller gives.
//!
//! ```text
//! pub fn diffuser_conical<T: Float>(d1: T, d2: T, angle: T, fd: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/diffuser.yaml` | `diffuser_conical` | `values.tsv diffuser_conical` |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d1", d1, "d2", d2)` (each finite and `> 0`, `d1 <= d2`); `angle`
//! finite and `0 < angle <= 180`; `fd` finite and `>= 0`. A result that is not finite is
//! `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = beta = d1 / d2`,
//! `om_n = 1 - b^n` from `Ratio::one_minus_pow(n)` (no cancellation near `b = 1`; the
//! fixtures have rows with `1 - b = 2^-20` and `2^-40`). `e = om_2 * om_2` (`= (1 - b^2)^2`).
//! `h = angle * pi / 360`; `fr = fd om_4 / (8 sin(h))`. Constants are `T::from_f64` of the
//! decimal literals; the branch tests use `angle` and `b` as given.
//!
//! ```text
//! angle <= 20:            K = 8.30 tan(h)^1.75 e + fr                                  (powf)
//! 20 < angle <= 60:       g = 1.366 sqrt(sin((angle - 15) * pi / 90)) - 0.170
//!                         b < 0.5: g = g - 3.28 (0.0625 - b^4) sqrt((angle - 20) / 40)
//!                         K = g e + fr
//! angle > 60, b < 0.5:    K = (1.205 - 3.28 (0.0625 - b^4) - 12.8 b^6 sqrt((angle - 60) / 120)) e
//! angle > 60, b >= 0.5:   K = (1.205 - 0.20 sqrt((angle - 60) / 120)) e
//! ```
//!
//! Above 60 degrees the friction term is not part of the correlation.

use crate::error::{Error, check_non_negative, check_positive, ratio, value};
use crate::float::Float;

/// The full cone angle, in degrees: finite and in `(0, 180]`.
fn check_cone_angle<T: Float>(angle: T) -> Result<(), Error> {
    if angle.is_finite() && angle > T::ZERO && angle <= T::from_f64(180.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite, greater than 0 and at most 180",
        })
    }
}

/// Tells you the loss in a cone that makes a pipe wider along its length. Use it to size a gradual
/// widening.
///
/// The loss coefficient of a conical diffuser from the diameter `d1` to the larger diameter
/// `d2`, referred to the velocity in `d1`.
///
/// `angle` is the full cone angle in degrees, lengths are in any one unit and `fd` is the
/// Darcy friction factor. With `b = d1 / d2`, `e = (1 - b^2)^2` and `h = angle * pi / 360`,
/// and with `fr = fd (1 - b^4) / (8 sin(h))` only when `angle <= 60`:
///
/// ```text
/// angle <= 20:          K = 8.30 tan(h)^1.75 e + fr
/// 20 < angle <= 60:     g = 1.366 sqrt(sin((angle - 15) * pi / 90)) - 0.170
///                       b < 0.5: g = g - 3.28 (0.0625 - b^4) sqrt((angle - 20) / 40)
///                       K = g e + fr
/// angle > 60, b < 0.5:  K = (1.205 - 3.28 (0.0625 - b^4)
///                            - 12.8 b^6 sqrt((angle - 60) / 120)) e
/// angle > 60, b >= 0.5: K = (1.205 - 0.20 sqrt((angle - 60) / 120)) e
/// ```
///
/// `1 - b^n` is `Ratio::one_minus_pow`, so equal diameters give exactly 0 and a ratio near 1
/// does not cancel. The branches do not join exactly at 20 degrees (about 0.5 percent); that
/// is the correlation. At 180 degrees and `b >= 0.5`, `K` is `1.005` times `(1 - b^2)^2`.
///
/// Checked domain: `d1 <= d2`, `0 < angle <= 180` and `fd >= 0`. The stated validity range of
/// the correlation is not checked (design point G4 of `PLAN.md`). `spec/diffuser.yaml`
/// records that range as missing (the book was not read). The recalled range is turbulent
/// flow, a Reynolds number above about `1e4`.
///
/// # Usage
///
/// Use for a conical expansion; use [`crate::expansion_sudden`] for an abrupt one.
/// Finite, positive diameters satisfy `d1 <= d2`, in one length unit; K uses
/// velocity in `d1`. The full cone `angle` is finite in `(0, 180]` degrees;
/// dimensionless Darcy factor `fd` is finite and nonnegative.
/// Equal diameters give zero; the branches do not join exactly at 20 degrees.
/// Do not supply the half-angle or radians. PLAN.md recalls turbulent flow
/// (Re above about `1e4`); this limit is not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d1` or `d2` is not finite or not greater than 0 (`d1`, then
/// `d2`), when `d1 > d2` (`d1`), when `angle` is not finite or not in `(0, 180]` (`angle`),
/// or when `fd` is not finite or is negative (`fd`). [`Error::NoValue`] when the result is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser_conical;
/// let k = diffuser_conical(0.05_f64, 0.1, 180.0, 0.0).unwrap();
/// let expected = 1.005 * (1.0_f64 - 0.5 * 0.5).powi(2);
/// assert!((k - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Use [`expansion_sudden`](crate::expansion_sudden) for an abrupt step. The matching narrowing is
/// [`contraction_conical`](crate::contraction_conical). Use
/// [`change_k_basis`](crate::change_k_basis) to refer K to the large pipe. Method: see
/// [diffuser](https://en.wikipedia.org/wiki/Diffuser_%28thermodynamics%29).
///
/// # See also
///
/// - [`expansion_sudden`](crate::expansion_sudden): abrupt expansion.
/// - [`contraction_conical`](crate::contraction_conical): tapered contraction.
/// - [`change_k_basis`](crate::change_k_basis): change the velocity reference.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/diffuser.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/diffuser.md#diffuser_conical. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn diffuser_conical<T: Float>(d1: T, d2: T, angle: T, fd: T) -> Result<T, Error> {
    let r = ratio("d1", d1, "d2", d2)?;
    check_cone_angle(angle)?;
    check_non_negative("fd", fd)?;

    let b = r.beta;
    let om2 = r.one_minus_pow(2);
    let e = om2 * om2;
    let h = angle * T::PI / T::from_f64(360.0);
    let fr = fd * r.one_minus_pow(4) / (T::from_f64(8.0) * h.sin());
    let twenty = T::from_f64(20.0);
    let sixty = T::from_f64(60.0);
    let half = T::from_f64(0.5);

    // Branch tests use `angle` and `b` as given. Above 60 degrees, `fr` is not used.
    let k = if angle <= twenty {
        T::from_f64(8.30) * h.tan().powf(T::from_f64(1.75)) * e + fr
    } else if angle <= sixty {
        let mut g = T::from_f64(1.366)
            * ((angle - T::from_f64(15.0)) * T::PI / T::from_f64(90.0))
                .sin()
                .sqrt()
            - T::from_f64(0.170);
        if b <= half {
            let b4 = (b * b) * (b * b);
            g = g - T::from_f64(3.28)
                * (T::from_f64(0.0625) - b4)
                * ((angle - twenty) / T::from_f64(40.0)).sqrt();
        }
        g * e + fr
    } else {
        let root = ((angle - sixty) / T::from_f64(120.0)).sqrt();
        let g = if b <= half {
            let b2 = b * b;
            let b4 = b2 * b2;
            let b6 = b4 * b2;
            T::from_f64(1.205)
                - T::from_f64(3.28) * (T::from_f64(0.0625) - b4)
                - T::from_f64(12.8) * b6 * root
        } else {
            T::from_f64(1.205) - T::from_f64(0.20) * root
        };
        g * e
    };
    value(k)
}

/// Tells you the loss in a widening pipe with curved walls. Use it when the change is smooth and
/// not a straight cone.
///
/// Curved-wall diffuser loss coefficient, referred to the velocity in `d1`.
///
/// Lengths use one common unit; the ratio difference avoids cancellation.
/// Formula and unchecked validity limits: `spec/diffuser_more.yaml` (book not read).
///
/// # Usage
///
/// Use for a curved-wall expansion with finite diameters `0 < d1 <= d2` and
/// finite length `l >= 0`, all in one length unit. Dimensionless K uses the
/// velocity in `d1`; equal diameters give zero. The correlation limits are not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid diameters (`0 < d1 <= d2`) or `l < 0`,
/// including nonfinite inputs, in signature order. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_curved;
/// assert_eq!(diffuser_curved(1.0_f64, 1.0, 0.5), Ok(0.0));
/// ```
///
/// # How it fits
///
/// Compare it with [`diffuser_conical`] for a straight cone and with
/// [`expansion_sudden`](crate::expansion_sudden) for a step. Method: see
/// [diffuser](https://en.wikipedia.org/wiki/Diffuser_%28thermodynamics%29).
///
/// # See also
///
/// - [`diffuser_conical`]: conical expansion.
/// - [`crate::expansion_sudden`]: abrupt expansion.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow, Wiley; fluids 1.3.1 (MIT), public function values only. All locator: missing; read: none. See `spec/diffuser_more.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/diffuser.md#diffuser_curved. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn diffuser_curved<T: Float>(d1: T, d2: T, l: T) -> Result<T, Error> {
    let r = ratio("d1", d1, "d2", d2)?;
    check_non_negative("l", l)?;
    let t = l / d1;
    let t2 = t * t;
    let phi = T::from_f64(1.01) - T::from_f64(0.624) * t + T::from_f64(0.30) * t2
        - T::from_f64(0.074) * t2 * t
        + T::from_f64(0.0070) * t2 * t2;
    let om2 = r.one_minus_pow(2);
    value(phi * (T::from_f64(1.43) - T::from_f64(1.3) * r.beta * r.beta) * om2 * om2)
}

/// Tells you the loss in a pipe reducer that you use backwards, so that the flow goes from the
/// small end to the large end.
///
/// Pipe reducer expansion loss coefficient, referred to the velocity in `d1`.
///
/// Lengths use one common unit; `fd1` and `fd2` are Darcy friction factors.
/// Formula and unchecked validity limits: `spec/diffuser_more.yaml` (book not read).
///
/// # Usage
///
/// Use for a pipe reducer carrying expanding flow with finite diameters
/// `0 < d1 < d2`, positive finite length `l`, and finite nonnegative Darcy
/// friction factors `fd1` and `fd2`. Dimensionless K uses velocity in `d1`.
/// Use one length unit throughout; the correlation limits are not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid diameters (`0 < d1 < d2`), `l <= 0`, or negative
/// friction factors, including nonfinite inputs, in signature order.
/// [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::diffuser::diffuser_pipe_reducer;
/// assert_eq!(diffuser_pipe_reducer(0.5_f32, 1.0, 0.5, 0.0, 0.0), Ok(0.0));
/// ```
///
/// # How it fits
///
/// Use [`diffuser_conical`] when you know the cone angle, and
/// [`diffuser_curved`] for curved walls. For the same reducer used the
/// normal way, use [`contraction_conical`](crate::contraction_conical). Method: see [Darcy friction
/// factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae).
///
/// # See also
///
/// - [`diffuser_conical`]: conical expansion with an included angle.
/// - [`diffuser_curved`]: curved-wall expansion.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow, Wiley; fluids 1.3.1 (MIT), public function values only. All locator: missing; read: none. See `spec/diffuser_more.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/diffuser.md#diffuser_pipe_reducer. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn diffuser_pipe_reducer<T: Float>(d1: T, d2: T, l: T, fd1: T, fd2: T) -> Result<T, Error> {
    let r = ratio("d1", d1, "d2", d2)?;
    if d1 == d2 {
        return Err(Error::InvalidInput {
            name: "d1",
            reason: "must be smaller than the other diameter",
        });
    }
    check_positive("l", l)?;
    check_non_negative("fd1", fd1)?;
    check_non_negative("fd2", fd2)?;
    let z = (d2 - d1) / (T::from_f64(1.2) * l);
    let b2 = r.beta * r.beta;
    value(
        T::from_f64(0.20) * fd1 * l / d1
            + fd1 * T::from_f64(1.2) * l * (T::ONE + z * z).sqrt() / (T::from_f64(8.0) * d2)
            + T::from_f64(0.20) * fd2 * (l / d2) * b2 * b2,
    )
}

pub use crate::uncertain::diffuser_u::*;
