//! Contractions: sudden (sharp-edged), rounded and conical, from the diameter `d1` to the
//! smaller diameter `d2`.
//!
//! Status: implemented. Row `CONTRACTIONS-SUDDEN-ROUNDED-CONICAL` writes this module and its
//! test file `tests/contraction.rs`, and sets `status: implemented` in the spec file named
//! below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). Each `K` is referred to the velocity in the
//! small diameter `d2`. Angles are in degrees (the full cone angle); lengths in any one unit;
//! `fd` is the Darcy friction factor that the caller gives.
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
/// See `spec/contraction.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error>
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
/// See `spec/contraction.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_rounded<T: Float>(d1: T, d2: T, rc: T) -> Result<T, Error>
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
/// See `spec/contraction.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_conical<T: Float>(d1: T, d2: T, angle: T, fd: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/contraction.yaml` | the three functions above | `values.tsv contraction_sudden` and the other names |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d2", d2, "d1", d1)` (each finite and `> 0`, `d2 <= d1`; the error
//! names `d2` when `d2 > d1`); `rc` finite, `>= 0` and `rc / d2 <= 1` (else
//! `InvalidInput` `rc`); `angle` finite and `0 < angle <= 180`; `fd` finite and `>= 0`. A
//! result that is not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = beta = d2 / d1`
//! and `om_n = 1 - b^n` from `Ratio::one_minus_pow(n)` (no cancellation near `b = 1`: the
//! fixtures have rows with `1 - b = 2^-20` and `2^-40`, where `K` goes to 0 and a form
//! `1.0 - b * b` fails). Constants are `T::from_f64` of the decimal literals.
//!
//! ```text
//! m  = 0.215 om_2 + 0.785 om_5               (= 1 - 0.215 b^2 - 0.785 b^5)
//! contraction_sudden:   l1 = 0.622 m;  K = 0.0696 om_5 (1 + l1)^2 + l1^2
//! contraction_rounded:  r = rc / d2;  q = (1 - r) / (1 + sqrt(r))    (= 1 - sqrt(r))
//!     s  = 0.30 q + 0.70 (1 - r);  s2 = s * s;  l1 = 0.622 (s2 * s2) m
//!     w  = (1 - b) + b q                     (= 1 - sqrt(r) b; 1 - b from Ratio::one_minus)
//!     K  = 0.0696 (1 - 0.569 r) w om_5 (1 + l1)^2 + l1^2
//! contraction_conical:  h = angle * pi / 360;  sh = sin(h)
//!     l1 = 0.622 (angle / 180)^0.8 m   (powf)
//!     K  = 0.0696 sh om_5 (1 + l1)^2 + l1^2 + fd om_4 / (8 sh)
//! ```
//!
//! [`contraction_beveled`] is a later addition: its spec is `spec/contraction_beveled.yaml`,
//! and its method and input rules are in its own doc.
//!
//! `contraction_sudden` with a very small `b` tends to the sharp entrance (0.570).

use crate::error::{Error, Ratio, check_non_negative, ratio, value};
use crate::float::Float;

/// `m = 0.215 (1 - b^2) + 0.785 (1 - b^5)` and `1 - b^5`, both from [`Ratio::one_minus_pow`].
fn poly_m<T: Float>(ratios: Ratio<T>) -> (T, T) {
    let one_minus_square = ratios.one_minus_pow(2);
    let one_minus_fifth = ratios.one_minus_pow(5);
    let m = T::from_f64(0.215) * one_minus_square + T::from_f64(0.785) * one_minus_fifth;
    (m, one_minus_fifth)
}

/// `lead * (1 - b^5) * (1 + l1)^2 + l1^2`, products associated to the left.
fn k_of<T: Float>(lead: T, one_minus_fifth: T, l1: T) -> T {
    let lam = T::ONE + l1;
    lead * one_minus_fifth * lam * lam + l1 * l1
}

/// `rc` finite, at least 0, and `rc / d2 <= 1` (compared as `rc <= d2`).
fn check_rc<T: Float>(rc: T, d2: T) -> Result<(), Error> {
    check_non_negative("rc", rc)?;
    if rc > d2 {
        Err(Error::InvalidInput {
            name: "rc",
            reason: "rc / d2 must be at most 1",
        })
    } else {
        Ok(())
    }
}

/// `angle` finite and `0 < angle <= 180` (degrees, the full cone angle).
fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    if angle.is_finite() && angle > T::ZERO && angle <= T::from_f64(180.0) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite, greater than 0 and at most 180",
        })
    }
}

/// The loss coefficient of a sudden (sharp-edged) contraction from the diameter `d1` to the
/// diameter `d2`, referred to the velocity in `d2`.
///
/// ```text
/// b = d2 / d1
/// m = 0.215 (1 - b^2) + 0.785 (1 - b^5)
/// l1 = 0.622 m
/// K = 0.0696 (1 - b^5) (1 + l1)^2 + l1^2
/// ```
///
/// `1 - b^n` is `(1 - b) (1 + b + ... + b^(n-1))`, so a ratio near 1 does not cancel.
/// `d1 = d2` gives exactly 0. A very small `b` tends to the sharp entrance (0.570).
///
/// Diameters in any one length unit. Both must be finite and greater than 0, and `d2` must
/// not be larger than `d1`.
///
/// The stated validity range of the correlation is missing (the book was not read) and is
/// not checked (design point G4 of `PLAN.md`).
///
/// # Usage
///
/// Use for an abrupt contraction; use [`contraction_rounded`] for a radiused inlet
/// or [`contraction_conical`] for a tapered one. K uses downstream velocity in `d2`.
/// `d1` and `d2` are finite, positive diameters in one length unit, with `d2 <= d1`;
/// equal diameters give zero. Do not reverse them or use upstream velocity for K.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d2`, then `d1`) when a diameter is not finite or not greater
/// than 0, and (`d2`) when `d2 > d1`; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction_sudden;
/// let k = contraction_sudden(0.1_f64, 0.05).unwrap();
/// let m = 0.215 * (1.0_f64 - 0.5_f64.powi(2)) + 0.785 * (1.0 - 0.5_f64.powi(5));
/// let l1 = 0.622 * m;
/// let expected = 0.0696 * (1.0 - 0.5_f64.powi(5)) * (1.0 + l1).powi(2) + l1 * l1;
/// assert!((k - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - [`contraction_rounded`]: radiused inlet.
/// - [`contraction_conical`]: taper with friction.
/// - [`expansion_sudden`](crate::expansion_sudden): abrupt increase in diameter.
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
/// See `spec/contraction.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error> {
    let ratios = ratio("d2", d2, "d1", d1)?;
    let (m, one_minus_fifth) = poly_m(ratios);
    let l1 = T::from_f64(0.622) * m;
    value(k_of(T::from_f64(0.0696), one_minus_fifth, l1))
}

/// The loss coefficient of a rounded contraction from the diameter `d1` to the diameter `d2`
/// with an inlet radius `rc`, referred to the velocity in `d2`.
///
/// ```text
/// b = d2 / d1
/// r = rc / d2
/// q = (1 - r) / (1 + sqrt(r))
/// s = 0.30 q + 0.70 (1 - r)
/// m = 0.215 (1 - b^2) + 0.785 (1 - b^5)
/// l1 = 0.622 s^4 m
/// w = (1 - b) + b q
/// K = 0.0696 (1 - 0.569 r) w (1 - b^5) (1 + l1)^2 + l1^2
/// ```
///
/// `l = 0` is the sudden contraction. Diameters and `l` are in one length unit; `d2 < d1`,
/// `l >= 0`, `0 < angle < 180`. The validity range is not checked (G4 of `PLAN.md`).
///
/// # Usage
///
/// Use for a contraction with an inlet radius; use [`contraction_sudden`] when
/// `rc = 0`, or [`contraction_conical`] for a taper. K uses velocity in `d2`.
/// Finite, positive diameters satisfy `d2 <= d1`; finite radius `rc` satisfies
/// `0 <= rc/d2 <= 1`. All lengths use one unit; equal diameters give zero.
/// Do not normalize the radius by `d1` or mix radius and diameter.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d2`, then `d1`, then `rc`) when a diameter is not finite or not
/// greater than 0, when `d2 > d1`, or when `rc` is not finite, is below 0, or `rc / d2 > 1`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction_rounded;
/// let k = contraction_rounded(0.1_f64, 0.05, 0.05).unwrap();
/// let expected = 0.0696 * (1.0 - 0.569) * (1.0 - 0.5) * (1.0 - 0.5_f64.powi(5));
/// assert!((k - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - [`contraction_sudden`]: zero-radius case.
/// - [`contraction_conical`]: tapered contraction.
/// - [`change_k_basis`](crate::change_k_basis): change the velocity reference.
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
/// See `spec/contraction.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_rounded<T: Float>(d1: T, d2: T, rc: T) -> Result<T, Error> {
    let ratios = ratio("d2", d2, "d1", d1)?;
    check_rc(rc, d2)?;
    let (m, one_minus_fifth) = poly_m(ratios);
    let r = rc / d2;
    let gap = T::ONE - r;
    let q = gap / (T::ONE + r.sqrt());
    let s = T::from_f64(0.30) * q + T::from_f64(0.70) * gap;
    let s2 = s * s;
    let l1 = T::from_f64(0.622) * (s2 * s2) * m;
    let w = ratios.one_minus + ratios.beta * q;
    let factor = T::ONE - T::from_f64(0.569) * r;
    let lead = T::from_f64(0.0696) * factor * w;
    value(k_of(lead, one_minus_fifth, l1))
}

/// The loss coefficient of a conical contraction from the diameter `d1` to the diameter `d2`
/// with full cone angle `angle` (degrees) and Darcy friction factor `fd`, referred to the
/// velocity in `d2`.
///
/// ```text
/// b = d2 / d1
/// m = 0.215 (1 - b^2) + 0.785 (1 - b^5)
/// h = angle * pi / 360
/// l1 = 0.622 (angle / 180)^0.8 m
/// K = 0.0696 sin(h) (1 - b^5) (1 + l1)^2 + l1^2 + fd (1 - b^4) / (8 sin(h))
/// ```
///
/// `1 - b^n` uses the product form of [`contraction_sudden`], so a ratio near 1 does not
/// cancel. `angle = 180` and `fd = 0` is the sudden contraction. `d1 = d2` gives exactly 0
/// for every finite `fd >= 0`.
///
/// Diameters in any one length unit. Both must be finite and greater than 0, and `d2` must
/// not be larger than `d1`. `angle` must be finite and in `(0, 180]`. `fd` must be finite
/// and at least 0 (the caller gives the Darcy friction factor).
///
/// The stated validity range of the correlation is missing (the book was not read) and is
/// not checked (design point G4 of `PLAN.md`).
///
/// # Usage
///
/// Use for a tapered contraction; use [`contraction_sudden`] for an abrupt step.
/// Finite, positive diameters satisfy `d2 <= d1`, in one length unit; K uses
/// velocity in `d2`. The full cone `angle` is finite in `(0, 180]` degrees;
/// dimensionless Darcy factor `fd` is finite and nonnegative.
/// Equal diameters give zero. Do not pass the half-angle, radians, or Fanning factor.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d2`, then `d1`, then `angle`, then `fd`) when a diameter is not
/// finite or not greater than 0, when `d2 > d1`, when `angle` is not finite or not in
/// `(0, 180]`, or when `fd` is not finite or is below 0; [`Error::NoValue`] when the result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{contraction_conical, contraction_sudden};
/// let k = contraction_conical(0.1_f64, 0.05, 180.0, 0.0).unwrap();
/// let sudden = contraction_sudden(0.1_f64, 0.05).unwrap();
/// assert!((k - sudden).abs() <= 16.0 * f64::EPSILON * sudden);
/// ```
///
/// # See also
///
/// - [`contraction_sudden`]: abrupt step.
/// - [`contraction_rounded`]: radiused inlet.
/// - [`diffuser_conical`](crate::diffuser_conical): tapered expansion.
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
/// See `spec/contraction.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_conical<T: Float>(d1: T, d2: T, angle: T, fd: T) -> Result<T, Error> {
    let ratios = ratio("d2", d2, "d1", d1)?;
    check_angle(angle)?;
    check_non_negative("fd", fd)?;
    let (m, one_minus_fifth) = poly_m(ratios);
    let half_sine = (angle * T::PI / T::from_f64(360.0)).sin();
    let l1 = T::from_f64(0.622) * (angle / T::from_f64(180.0)).powf(T::from_f64(0.8)) * m;
    let one_minus_fourth = ratios.one_minus_pow(4);
    let friction = fd * one_minus_fourth / (T::from_f64(8.0) * half_sine);
    value(k_of(T::from_f64(0.0696) * half_sine, one_minus_fifth, l1) + friction)
}

/// The loss coefficient of a beveled contraction from the diameter `d1` to the diameter `d2`
/// with a bevel of length `l` and full angle `angle` (degrees), referred to the velocity in
/// `d2`.
///
/// ```text
/// b = d2 / d1
/// h = angle * pi / 360
/// cb = (l / d2) 2 b tan(h) / (1 - b)
/// m = 0.215 (1 - b^2) + 0.785 (1 - b^5)
/// l1 = 0.622 (1 + cb ((angle / 180)^0.8 - 1)) m
/// K = 0.0696 (1 + cb (sin(h) - 1)) (1 - b^5) (1 + l1)^2 + l1^2
/// ```
///
/// `1 - b^n` uses the product form of [`contraction_sudden`]. `l = 0` is the sudden
/// contraction. Lengths in one unit; `d2 < d1`, `l >= 0`, `0 < angle < 180`. The validity
/// range is not checked (G4 of `PLAN.md`); a large `cb` is not rejected.
///
/// # Usage
///
/// Use for a pipe contraction from `d1` to `d2` with a bevel of length `l` and included angle `angle`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d2`, then `d1`, then `l`, then `angle`) when a diameter is not
/// finite or not greater than 0, when `d2 >= d1`, when `l` is not finite or is below 0, or
/// when `angle` is not finite or not in `(0, 180)`; [`Error::NoValue`] when the result is not
/// finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::contraction::{contraction_beveled, contraction_sudden};
/// assert_eq!(
///     contraction_beveled(1.0_f64, 0.5, 0.0, 45.0),
///     contraction_sudden(1.0, 0.5)
/// );
/// ```
///
/// # See also
///
/// - [`contraction_sudden`]: no bevel.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; the correlation as recalled; book not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; contraction_beveled called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/contraction_beveled.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn contraction_beveled<T: Float>(d1: T, d2: T, l: T, angle: T) -> Result<T, Error> {
    let ratios = ratio("d2", d2, "d1", d1)?;
    if d2 >= d1 {
        return Err(Error::InvalidInput {
            name: "d2",
            reason: "must be smaller than d1",
        });
    }
    check_non_negative("l", l)?;
    let straight = T::from_f64(180.0);
    if !(angle.is_finite() && angle > T::ZERO && angle < straight) {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite, greater than 0 and below 180",
        });
    }
    let (m, one_minus_fifth) = poly_m(ratios);
    let half = angle * T::PI / T::from_f64(360.0);
    let cb = (l / d2) * T::TWO * ratios.beta * half.tan() / ratios.one_minus;
    let power = (angle / straight).powf(T::from_f64(0.8));
    // l1 is lambda - 1, kept apart from lambda so that it does not cancel near b = 1.
    let l1 = T::from_f64(0.622) * (T::ONE + cb * (power - T::ONE)) * m;
    let lead = T::from_f64(0.0696) * (T::ONE + cb * (half.sin() - T::ONE));
    value(k_of(lead, one_minus_fifth, l1))
}
