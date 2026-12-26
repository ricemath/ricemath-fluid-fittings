//! Pipe entrances (from a large reservoir into a pipe) and the pipe exit.
//!
//! Status: implemented. Row `ENTRANCES-AND-EXIT`. Spec: `spec/entrance.yaml`.
//! The functions below keep the signatures, the input rules and the method of this doc.
//!
//! Functions (each signature is exact; the spec file holds the formula, the input rules, the
//! citations and the routes). Each `K` is referred to the velocity in the
//! pipe, except `entrance_beveled_orifice`, which uses the orifice velocity.
//! Angles are in degrees; lengths in any one unit.
//!
//! ```text
//! #[must_use] pub fn entrance_sharp<T: Float>() -> T
//! pub fn entrance_rounded<T: Float>(d: T, rc: T) -> Result<T, Error>
//! pub fn entrance_angled<T: Float>(angle: T) -> Result<T, Error>
//! pub fn entrance_beveled<T: Float>(d: T, l: T, angle: T) -> Result<T, Error>
//! pub fn entrance_distance<T: Float>(d: T, t: T) -> Result<T, Error>
//! #[must_use] pub fn exit_normal<T: Float>() -> T
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/entrance.yaml` | the six functions above | `values.tsv entrance_rounded` and the other names |
//!
//! Input rules (checked first, in the order of the signature; `crate::error::check_positive`
//! and `check_non_negative`, else an `Error::InvalidInput` with the name of the argument):
//! `d` finite and `> 0`; `rc`, `l`, `t` finite and `>= 0`; `entrance_angled`: `angle` finite,
//! `0 < angle <= 90`; `entrance_beveled`: `angle` finite, `0 <= angle <= 90`. A result that is
//! not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (design point G7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals.
//!
//! ```text
//! entrance_sharp = 0.57;   exit_normal = 1.0
//! entrance_rounded: r = rc / d;  r > 1: 0.03;  else
//!     s  = 0.30 (1 - r) / (1 + sqrt(r)) + 0.70 (1 - r)      (= 1 - 0.30 sqrt(r) - 0.70 r)
//!     l1 = 0.622 s^4  (s2 = s * s, l1 = 0.622 * (s2 * s2));   lam = 1 + l1
//!     K  = 0.0696 (1 - 0.569 r) lam^2 + l1^2
//! entrance_angled: c = cos(angle * pi / 180);  K = 0.57 + c (0.30 + 0.20 c)
//! entrance_beveled: x = l / d;  a = angle / 90;  cb = (1 - a) a^(1 / (1 + x))  (powf)
//!     l1 = 0.622 (1 - 1.5 cb x^((1 - x^0.25) / 2))  (powf; x = 0 gives x^(1/2) = 0)
//!     K  = 0.0696 (1 - cb x) (1 + l1)^2 + l1^2
//! entrance_distance: r = t / d;  r > 0.05: 0.57;  else K = 1.12 + r (-22 + r (216 + 80 r))
//! ```
//!
//! The branch tests use the computed ratio (`r > 1`, `r > 0.05`). `entrance_rounded` with
//! `rc = 0` and `entrance_beveled` with `l = 0` give the sharp-edged value 0.5700 (to four
//! digits; the correlations are not exactly continuous there).

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;

/// Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input,
/// because the loss has one fixed value.
///
/// The loss coefficient of a sharp-edged pipe entrance, referred to the pipe velocity:
/// `K = 0.57`.
///
/// There is no argument. The stated validity range of the correlation is missing (books
/// not read; `range_note` of `spec/entrance.yaml`) and is not checked (design point G4 of
/// `PLAN.md`). The range recalled there is turbulent flow, Reynolds number above about ten
/// thousand. The error against measurements is not stated.
///
/// # Usage
///
/// Use for a sharp-edged entrance from a large reservoir; use [`entrance_rounded`]
/// for an inlet radius or [`entrance_beveled`] for a bevel.
/// There are no inputs; dimensionless K uses the pipe velocity.
/// Do not use this entrance value for an exit: use [`exit_normal`].
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance_sharp;
/// assert_eq!(entrance_sharp::<f64>(), 0.57);
/// ```
///
/// # How it fits
///
/// Use [`entrance_rounded`] or
/// [`entrance_beveled`] for other edges. Do not use it for an exit: use
/// [`exit_normal`]. Give the K to [`pressure_drop`](crate::pressure_drop).
/// Method: see [vena contracta](https://en.wikipedia.org/wiki/Vena_contracta).
///
/// # See also
///
/// - [`entrance_rounded`]: radiused inlet.
/// - [`entrance_beveled`]: beveled inlet.
/// - [`exit_normal`]: flow leaving the pipe.
#[must_use]
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; Idelchik, I. E., Handbook of Hydraulic Resistance (any edition); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/entrance.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/entrance.md#entrance_sharp. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn entrance_sharp<T: Float>() -> T {
    T::from_f64(0.57)
}

/// Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers
/// the loss.
///
/// The loss coefficient of a rounded pipe entrance, referred to the pipe velocity.
///
/// `r = rc / d`. For `r > 1`, `K = 0.03`. Otherwise, with
/// `s = 0.30 (1 - r) / (1 + sqrt(r)) + 0.70 (1 - r)`:
///
/// ```text
/// l1 = 0.622 s^4,   lam = 1 + l1,   K = 0.0696 (1 - 0.569 r) lam^2 + l1^2
/// ```
///
/// `s^4` is `(s * s) * (s * s)`. The branch uses the computed ratio. `rc = 0` gives
/// 0.5700 to four digits (not exactly the sharp value 0.57).
///
/// Checked input, in order: `d` finite and `> 0`, then `rc` finite and `>= 0`. The stated
/// validity range is missing (books not read; `range_note` of `spec/entrance.yaml`) and is
/// not checked (design point G4 of `PLAN.md`). The recalled range is turbulent flow,
/// Reynolds number above about ten thousand. The error against measurements is not stated.
///
/// # Usage
///
/// Use for an inlet with a rounded edge; use [`entrance_sharp`] for a sharp edge.
/// `d` is finite and positive; inlet radius `rc` is finite and nonnegative,
/// in the same length unit. Dimensionless K uses the pipe velocity.
/// `rc/d > 1` returns 0.03; `rc = 0` only approximates the sharp value.
/// Do not confuse inlet radius with pipe diameter or assume exact continuity.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d`, then `rc`) when an argument is not finite or is outside
/// the domain above; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance_rounded;
/// let k = entrance_rounded(0.1_f64, 0.1).unwrap();
/// let expected = 0.0696 * (1.0 - 0.569);
/// assert!((k - expected).abs() <= 32.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Use [`entrance_sharp`] for a square edge and
/// [`entrance_beveled`] for a sloped edge. Give the K to
/// [`pressure_drop`](crate::pressure_drop).
///
/// # See also
///
/// - [`entrance_sharp`]: sharp-edged entrance.
/// - [`entrance_beveled`]: beveled edge.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; Idelchik, I. E., Handbook of Hydraulic Resistance (any edition); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/entrance.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/entrance.md#entrance_rounded. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn entrance_rounded<T: Float>(d: T, rc: T) -> Result<T, Error> {
    check_positive("d", d)?;
    check_non_negative("rc", rc)?;
    let r = rc / d;
    if r > T::ONE {
        return value(T::from_f64(0.03));
    }
    let one = T::ONE;
    let om = one - r;
    let s = T::from_f64(0.30) * om / (one + r.sqrt()) + T::from_f64(0.70) * om;
    let s2 = s * s;
    let l1 = T::from_f64(0.622) * (s2 * s2);
    let lam = one + l1;
    value(T::from_f64(0.0696) * (one - T::from_f64(0.569) * r) * lam * lam + l1 * l1)
}

/// Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. Use
/// it for an entrance that is cut at a slant.
///
/// The loss coefficient of an angled pipe entrance, referred to the pipe velocity.
///
/// `c = cos(angle * pi / 180)` and `K = 0.57 + c (0.30 + 0.20 c)`. `angle` is in degrees.
/// At 90 degrees, `K` is 0.57 within a few units of epsilon (cosine of `pi / 2` is not a
/// bit-exact zero).
///
/// Checked input: `angle` finite and `0 < angle <= 90`. The stated validity range is
/// missing (books not read; `range_note` of `spec/entrance.yaml`) and is not checked
/// (design point G4 of `PLAN.md`). The recalled range is the same angle interval. The error
/// against measurements is not stated.
///
/// # Usage
///
/// Use for an angled entrance; use [`entrance_sharp`] for the normal sharp case.
/// `angle` is finite in `(0, 90]` degrees, with 90 degrees giving approximately
/// 0.57. Dimensionless K uses the pipe velocity.
/// Do not supply radians; zero degrees is invalid (unlike [`entrance_beveled`]).
/// The spec's stated validity range is missing (book not read); PLAN.md recalls
/// the same angle interval, and correlation validity is not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`angle`) when the angle is not finite or not in `(0, 90]`;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance_angled;
/// let k = entrance_angled(90.0_f64).unwrap();
/// assert!((k - 0.57).abs() <= 16.0 * f64::EPSILON * 0.57);
/// ```
///
/// # How it fits
///
/// Use [`entrance_sharp`] for the square case and
/// [`entrance_beveled`] for a bevel on the pipe wall.
///
/// # See also
///
/// - [`entrance_sharp`]: normal sharp entrance.
/// - [`entrance_beveled`]: bevel geometry.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; Idelchik, I. E., Handbook of Hydraulic Resistance (any edition); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/entrance.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Idelchik, I. E. (any edition), Handbook of Hydraulic Resistance: missing; formula; not read. Method: docs/methods/entrance.md#entrance_angled. Status: gap: only the book is named (Idelchik, edition not known) and it was not read; the correlation was recalled; the function stays in the gap list.
pub fn entrance_angled<T: Float>(angle: T) -> Result<T, Error> {
    if !(angle.is_finite() && angle > T::ZERO && angle <= T::from_f64(90.0)) {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite, greater than 0 and at most 90",
        });
    }
    let c = (angle * T::PI / T::from_f64(180.0)).cos();
    value(T::from_f64(0.57) + c * (T::from_f64(0.30) + T::from_f64(0.20) * c))
}

/// Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the
/// wall).
///
/// The loss coefficient of a beveled pipe entrance, referred to the pipe velocity.
///
/// `x = l / d` and `a = angle / 90` (`angle` in degrees). With `cb = (1 - a) a^(1 / (1 + x))`:
///
/// ```text
/// l1 = 0.622 (1 - 1.5 cb x^((1 - x^0.25) / 2))
/// K  = 0.0696 (1 - cb x) (1 + l1)^2 + l1^2
/// ```
///
/// Powers use [`Float::powf`]. At `x = 0` the power is `0^0.5 = 0`, so `l = 0` gives 0.5700
/// to four digits for every allowed angle.
///
/// Checked input, in order: `d` finite and `> 0`, `l` finite and `>= 0`, `angle` finite and
/// `0 <= angle <= 90`. The stated validity range is missing (books not read; `range_note`
/// of `spec/entrance.yaml`) and is not checked (design point G4 of `PLAN.md`). The recalled
/// range is turbulent flow, Reynolds number above about ten thousand. The error against
/// measurements is not stated.
///
/// # Usage
///
/// Use for a beveled inlet; use [`entrance_rounded`] for a curved inlet edge.
/// `d` is finite and positive; bevel length `l` is finite and nonnegative,
/// in the same length unit. `angle` is finite in `[0, 90]` degrees.
/// Dimensionless K uses the pipe velocity. Zero length approximates the sharp
/// value; do not assume exact equality or supply radians.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d`, then `l`, then `angle`) when an argument is not finite or
/// is outside the domain above; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance_beveled;
/// let k = entrance_beveled(0.1_f64, 0.1, 45.0).unwrap();
/// let cb = 0.5 * 0.5_f64.sqrt();
/// let l1 = 0.622 * (1.0 - 1.5 * cb);
/// let expected = 0.0696 * (1.0 - cb) * (1.0 + l1).powi(2) + l1 * l1;
/// assert!((k - expected).abs() <= 16.0 * f64::EPSILON * expected);
/// ```
///
/// # How it fits
///
/// Use [`entrance_rounded`] for a curved edge and
/// [`entrance_angled`] for a slanted pipe end. For a bevel in an orifice
/// plate, use [`entrance_beveled_orifice`]. Method: see
/// [chamfer](https://en.wikipedia.org/wiki/Chamfer).
///
/// # See also
///
/// - [`entrance_rounded`]: curved edge.
/// - [`entrance_sharp`]: sharp edge.
/// - [`entrance_angled`]: angled entrance.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; Idelchik, I. E., Handbook of Hydraulic Resistance (any edition); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/entrance.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/entrance.md#entrance_beveled. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn entrance_beveled<T: Float>(d: T, l: T, angle: T) -> Result<T, Error> {
    check_positive("d", d)?;
    check_non_negative("l", l)?;
    if !(angle.is_finite() && angle >= T::ZERO && angle <= T::from_f64(90.0)) {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite and from 0 to 90 degrees",
        });
    }
    let one = T::ONE;
    let x = l / d;
    let a = angle / T::from_f64(90.0);
    let cb = (one - a) * a.powf(one / (one + x));
    let expo = (one - x.powf(T::from_f64(0.25))) / T::TWO;
    let l1 = T::from_f64(0.622) * (one - T::from_f64(1.5) * cb * x.powf(expo));
    let lam = one + l1;
    value(T::from_f64(0.0696) * (one - cb * x) * lam * lam + l1 * l1)
}

/// Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice
/// plate with a cut edge.
///
/// Beveled orifice entrance from a reservoir; `K` uses the velocity in `d_o` entering pipe `d`.
/// With `b = d_o/d`, `t = l/d_o`, and `g = angle/90`, the method is:
/// `cb = (1-g) g^(1/(1+t))`, `lam = 1 + 0.622 (1-cb t^((1-t^0.25)/2))`,
/// `K = 0.0696 (1-cb t) lam^2 + (lam-b^2)^2`.
/// Powers use [`Float::powf`], including `0^p = 0` for positive `p`.
/// Rennels and Hudson, recalled without reading the source; see `spec/entrance_orifice.yaml`.
/// Re above about 1e4 is recalled, not checked; stated range and measurement error are missing.
///
/// # Usage
///
/// Use for a flush orifice-type entrance with a bevel, when the orifice diameter `d_o` is below pipe diameter `d`.
///
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs or inputs outside the domain:
/// first `d_o > 0`, then `d > 0`, then `d_o <= d`, then `l >= 0`, then
/// `0 <= angle <= 90` degrees. [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_fluid_fittings::entrance::entrance_beveled_orifice;
/// let k = entrance_beveled_orifice(1.0_f64, 0.5, 0.0, 45.0).unwrap();
/// assert!(k > 2.0);
/// ```
///
/// # How it fits
///
/// Use [`entrance_beveled`] when there is no plate. For the loss of a
/// plate in a metering run, see [`orifice_loss_coefficient`](crate::orifice_loss_coefficient). Use
/// [`change_k_basis`](crate::change_k_basis) to refer K to the pipe. Method: see [orifice
/// plate](https://en.wikipedia.org/wiki/Orifice_plate).
///
/// # See also
///
/// - [`entrance_beveled`]: bevel without an orifice.
/// - [`entrance_sharp`]: sharp edge.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow, Wiley; fluids 1.3.1 (Caleb Bell), MIT. All locator: missing; read: none. See `spec/entrance_orifice.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/entrance.md#entrance_beveled_orifice. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn entrance_beveled_orifice<T: Float>(d: T, d_o: T, l: T, angle: T) -> Result<T, Error> {
    let b = crate::error::ratio("d_o", d_o, "d", d)?.beta;
    check_non_negative("l", l)?;
    if !(angle.is_finite() && angle >= T::ZERO && angle <= T::from_f64(90.0)) {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite and from 0 to 90 degrees",
        });
    }
    let one = T::ONE;
    let t = l / d_o;
    let g = angle / T::from_f64(90.0);
    let cb = (one - g) * g.powf(one / (one + t));
    let expo = (one - t.powf(T::from_f64(0.25))) / T::TWO;
    let lam = one + T::from_f64(0.622) * (one - cb * t.powf(expo));
    let delta = lam - b * b;
    value(T::from_f64(0.0696) * (one - cb * t) * lam * lam + delta * delta)
}

/// Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. Use it
/// for a pipe that is not flush with the tank wall.
///
/// The loss coefficient of a re-entrant pipe entrance at a wall distance `t`, referred to
/// the pipe velocity.
///
/// `r = t / d`. For `r > 0.05`, `K = 0.57`. Otherwise
/// `K = 1.12 + r (-22 + r (216 + 80 r))`. The branch uses the computed ratio. `r = 0`
/// gives 1.12.
///
/// Checked input, in order: `d` finite and `> 0`, then `t` finite and `>= 0`. The stated
/// validity range is missing (books not read; `range_note` of `spec/entrance.yaml`) and is
/// not checked (design point G4 of `PLAN.md`). The recalled range is turbulent flow,
/// Reynolds number above about ten thousand. The error against measurements is not stated.
///
/// # Usage
///
/// Use for a re-entrant entrance with wall distance `t`; use [`entrance_sharp`]
/// for a sharp-edged entrance. Dimensionless K uses the pipe velocity.
/// `d` is finite and positive; `t` is finite and nonnegative, in the same unit.
/// `t/d > 0.05` gives 0.57; `t = 0` gives 1.12, not the sharp value.
/// Do not mix length units or substitute a rounding radius for `t`.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d`, then `t`) when an argument is not finite or is outside the
/// domain above; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::entrance_distance;
/// assert_eq!(entrance_distance(0.1_f64, 0.01), Ok(0.57));
/// ```
///
/// # How it fits
///
/// Compare it with [`entrance_sharp`] and
/// [`entrance_rounded`]. Give the K to
/// [`pressure_drop`](crate::pressure_drop).
///
/// # See also
///
/// - [`entrance_sharp`]: sharp-edged entrance.
/// - [`entrance_rounded`]: rounding radius instead of wall distance.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; Idelchik, I. E., Handbook of Hydraulic Resistance (any edition); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/entrance.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: docs/methods/entrance.md#entrance_distance. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.
pub fn entrance_distance<T: Float>(d: T, t: T) -> Result<T, Error> {
    check_positive("d", d)?;
    check_non_negative("t", t)?;
    let r = t / d;
    let k = if r > T::from_f64(0.05) {
        T::from_f64(0.57)
    } else {
        T::from_f64(1.12)
            + r * (T::from_f64(-22.0) + r * (T::from_f64(216.0) + T::from_f64(80.0) * r))
    };
    value(k)
}

/// Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the
/// loss has one fixed value.
///
/// The loss coefficient of a pipe exit into a large reservoir, referred to the pipe
/// velocity: `K = 1` (the whole velocity head is lost).
///
/// There is no argument. The stated validity range of the correlation is missing (books
/// not read; `range_note` of `spec/entrance.yaml`) and is not checked (design point G4 of
/// `PLAN.md`). The range recalled there is turbulent flow, Reynolds number above about ten
/// thousand. The error against measurements is not stated.
///
/// # Usage
///
/// Use when a pipe discharges into a large reservoir and loses its velocity head;
/// use [`entrance_sharp`] for flow entering a pipe instead.
/// There are no inputs; dimensionless K uses the pipe velocity.
/// Do not apply this value at a different velocity reference without changing basis.
/// PLAN.md recalls turbulent flow (Re above about `1e4`); this validity limit is
/// not checked and the book was not read.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::exit_normal;
/// assert_eq!(exit_normal::<f64>(), 1.0);
/// ```
///
/// # How it fits
///
/// Use [`entrance_sharp`] for flow that enters a pipe. Give the K to
/// [`pressure_drop`](crate::pressure_drop).
///
/// # See also
///
/// - [`entrance_sharp`]: flow entering the pipe.
/// - [`pressure_drop`](crate::pressure_drop): convert K to pressure loss.
/// - [`change_k_basis`](crate::change_k_basis): change the velocity reference.
#[must_use]
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: Rennels, D. C. and Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide, Wiley; Idelchik, I. E., Handbook of Hydraulic Resistance (any edition); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/entrance.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// derived in this repository. Method: docs/methods/entrance.md#exit_normal. Status: complete.
pub fn exit_normal<T: Float>() -> T {
    T::from_f64(1.0)
}

pub use crate::uncertain::entrance_u::*;
