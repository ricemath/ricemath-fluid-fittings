//! The square-edged orifice plate of ISO 5167-2: the discharge coefficient
//! (Reader-Harris/Gallagher equation), the expansibility factor, the pressure loss and the
//! loss coefficient.
//!
//! Status: implemented. Row `ORIFICE-PLATE-ISO-5167-2` writes this module and its test file
//! `tests/orifice.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). SI units: `d` (pipe) and `d_o` (orifice) in
//! m, `re_d` the Reynolds number of the pipe, pressures in Pa, `kappa` the isentropic
//! exponent, `c` a discharge coefficient.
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
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_coefficient<T: Float>(d: T, d_o: T, re_d: T, taps: Taps) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_expansibility<T: Float>(d: T, d_o: T, p1: T, p2: T, kappa: T) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_pressure_loss<T: Float>(d: T, d_o: T, c: T, dp: T) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_loss_coefficient<T: Float>(d: T, d_o: T, c: T) -> Result<T, Error>
//! ```
//!
//! `Taps` is `crate::meter::Taps` (`Corner`, `Flange`, `DAndHalfD`).
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/orifice.yaml` | the four functions above | `values.tsv orifice_coefficient` and the other names |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d_o", d_o, "d", d)` (each finite and `> 0`, `d_o <= d`);
//! `orifice_coefficient` also needs `d_o < d` (else `InvalidInput` `d_o`); `re_d`, `p1`,
//! `p2`, `kappa`, `c` finite and `> 0`; `p2 <= p1` (else `InvalidInput` `p2`); `dp` finite
//! and `>= 0`. A result that is not finite is `Error::NoValue`. The stated ranges of ISO
//! 5167-2 are documented, not checked (design point G4).
//!
//! Method (design point G8 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = d_o / d`,
//! `om_n = 1 - b^n` from `Ratio::one_minus_pow(n)`, `b2 = b * b`, `b4 = b2 * b2`,
//! `b8 = b4 * b4`. Constants are `T::from_f64` of the decimal literals.
//!
//! ```text
//! orifice_coefficient (the terms added in this order):
//!   Corner: L1 = L2 = 0;  DAndHalfD: L1 = 1, L2 = 0.47;  Flange: L1 = L2 = 0.0254 / d
//!   a  = (19000 b / re_d)^0.8
//!   C  = 0.5961 + 0.0261 b2 - 0.216 b8
//!      + 0.000521 (1e6 b / re_d)^0.7
//!      + (0.0188 + 0.0063 a) b^3.5 (1e6 / re_d)^0.3
//!      + (0.043 + 0.080 exp(-10 L1) - 0.123 exp(-7 L1)) (1 - 0.11 a) b4 / om_4
//!      - 0.031 (m2 - 0.8 m2^1.1) b^1.3,       m2 = 2 L2 / om_1  (om_1 = Ratio::one_minus)
//!      + (d < 0.07112 only) 0.011 (0.75 - b) (2.8 - d / 0.0254)
//!   (all powers with a non-integer exponent by powf; powf(0, 1.1) = 0)
//! orifice_expansibility:  u = (p1 - p2) / p1;  w = -exp_m1(ln_1p(-u) / kappa)  (= 1 - (p2/p1)^(1/kappa))
//!   eps = 1 - (0.351 + 0.256 b4 + 0.93 b8) w
//! orifice_pressure_loss:  cb = c b2;  q = sqrt(om_4 + cb * cb)   (= sqrt(1 - b^4 (1 - c^2)))
//!   loss = om_4 / ((q + cb) (q + cb)) * dp       (= (q - cb) / (q + cb) dp, no cancellation)
//! orifice_loss_coefficient:  g = om_4 / ((q + cb) cb);  K = g * g   (= (q / cb - 1)^2)
//! ```
//!
//! `orifice_loss_coefficient` is referred to the velocity in the pipe `d`.

use crate::error::{Error, Ratio, check_non_negative, check_positive, ratio, value};
use crate::float::Float;
use crate::meter::Taps;

/// Upstream `L1` and downstream `L2'` of the Reader-Harris/Gallagher equation.
///
/// Corner taps are both 0. D and D/2 taps are `1` and `0.47`. Flange taps are both
/// `0.0254 / d` (the diameter is in metres).
fn tap_lengths<T: Float>(d: T, taps: Taps) -> (T, T) {
    match taps {
        Taps::Corner => (T::ZERO, T::ZERO),
        Taps::DAndHalfD => (T::ONE, T::from_f64(0.47)),
        Taps::Flange => {
            let length = T::from_f64(0.0254) / d;
            (length, length)
        }
    }
}

/// The Reader-Harris/Gallagher coefficient. Terms are added in the order of the module doc.
fn reader_harris<T: Float>(d: T, plate: Ratio<T>, re_d: T, taps: Taps) -> T {
    let beta = plate.beta;
    let square = beta * beta;
    let fourth = square * square;
    let eighth = fourth * fourth;
    let (upstream, downstream) = tap_lengths(d, taps);
    let a_term = (T::from_f64(19_000.0) * beta / re_d).powf(T::from_f64(0.8));
    let m2 = T::TWO * downstream / plate.one_minus;
    let mut total =
        T::from_f64(0.5961) + T::from_f64(0.0261) * square - T::from_f64(0.216) * eighth;
    total =
        total + T::from_f64(0.000_521) * (T::from_f64(1e6) * beta / re_d).powf(T::from_f64(0.7));
    total = total
        + (T::from_f64(0.0188) + T::from_f64(0.0063) * a_term)
            * beta.powf(T::from_f64(3.5))
            * (T::from_f64(1e6) / re_d).powf(T::from_f64(0.3));
    let tap = T::from_f64(0.043) + T::from_f64(0.080) * (-T::from_f64(10.0) * upstream).exp()
        - T::from_f64(0.123) * (-T::from_f64(7.0) * upstream).exp();
    let gap4 = plate.one_minus_pow(4);
    total = total + tap * (T::ONE - T::from_f64(0.11) * a_term) * fourth / gap4;
    // `powf(0, 1.1)` is 0, which is the corner-tap value of `m2^1.1`.
    total = total
        - T::from_f64(0.031)
            * (m2 - T::from_f64(0.8) * m2.powf(T::from_f64(1.1)))
            * beta.powf(T::from_f64(1.3));
    if d < T::from_f64(0.07112) {
        total = total
            + T::from_f64(0.011)
                * (T::from_f64(0.75) - beta)
                * (T::from_f64(2.8) - d / T::from_f64(0.0254));
    }
    total
}

/// `cb = C * beta^2` and `q = sqrt(1 - beta^4 * (1 - C^2))` in the stable form.
///
/// Returns `(1 - beta^4, q, cb)`. `1 - beta^4` is computed without cancellation, so a beta near 1
/// does not cancel.
fn root_terms<T: Float>(c: T, plate: Ratio<T>) -> (T, T, T) {
    let square = plate.beta * plate.beta;
    let cb = c * square;
    let gap4 = plate.one_minus_pow(4);
    let q = (gap4 + cb * cb).sqrt();
    (gap4, q, cb)
}

/// The discharge coefficient of a square-edged orifice plate (Reader-Harris/Gallagher,
/// ISO 5167-2) for the pipe diameter `d` (m), the orifice diameter `d_o` (m), the pipe
/// Reynolds number `re_d` and the pressure taps.
///
/// `beta = d_o / d`. With `A = (19000 beta / Re_D)^0.8` and `M2' = 2 L2' / (1 - beta)`:
///
/// ```text
/// C = 0.5961 + 0.0261 beta^2 - 0.216 beta^8
///   + 0.000521 (1e6 beta / Re_D)^0.7
///   + (0.0188 + 0.0063 A) beta^3.5 (1e6 / Re_D)^0.3
///   + (0.043 + 0.080 exp(-10 L1) - 0.123 exp(-7 L1)) (1 - 0.11 A) beta^4 / (1 - beta^4)
///   - 0.031 (M2' - 0.8 M2'^1.1) beta^1.3
///   + 0.011 (0.75 - beta) (2.8 - d / 0.0254)    only when d < 0.07112
/// ```
///
/// `L1` and `L2'` are 0 (corner), `0.0254 / d` (flange) or `1` and `0.47` (D and D/2). The
/// terms are added in that order. Powers that are not integers use `powf`.
///
/// Stated range of ISO 5167-2, as recalled (the standard was not read; documented, not
/// checked, design point G4): `50 mm <= d <= 1000 mm`, `d_o >= 12.5 mm`,
/// `0.1 <= beta <= 0.75`, `Re_D >= 5000` (more for a large beta). The uncertainty of `C`
/// stated by the standard is not given here.
///
/// # Usage
///
/// Use for a square-edged orifice plate; for a nozzle use the nozzle coefficients.
/// `d`, `d_o` in metres, `0 < d_o < d`; `re_d > 0` is the pipe Reynolds number.
/// Recalled range: `50 mm <= d <= 1000 mm`, `d_o >= 12.5 mm`,
/// `0.1 <= beta <= 0.75`, `re_d >= 5000` (not checked).
/// Common mistakes: diameters in mm (the flange and small-pipe terms need metres), or
/// the orifice Reynolds number instead of the pipe one.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d_o` or `d` is not finite or not greater than 0 (`d_o`,
/// then `d`), when `d_o >= d` (`d_o`), or when `re_d` is not finite or not greater than 0.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{Taps, orifice_coefficient};
/// let c = orifice_coefficient(0.1_f64, 0.05, 1.0e6, Taps::Corner).unwrap();
/// assert!((c - 0.604).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`orifice_expansibility`]: the gas correction of the plate.
/// - [`orifice_pressure_loss`]: the permanent loss, from this coefficient.
/// - [`isa_1932_nozzle_coefficient`](crate::isa_1932_nozzle_coefficient): a nozzle instead.
/// - [`mass_flow`](crate::mass_flow): the flow from a differential pressure.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_coefficient<T: Float>(d: T, d_o: T, re_d: T, taps: Taps) -> Result<T, Error> {
    let plate = ratio("d_o", d_o, "d", d)?;
    if d_o >= d {
        return Err(Error::InvalidInput {
            name: "d_o",
            reason: "must be smaller than the pipe diameter",
        });
    }
    check_positive("re_d", re_d)?;
    value(reader_harris(d, plate, re_d, taps))
}

/// The expansibility factor of an orifice plate (ISO 5167-2):
/// `eps = 1 - (0.351 + 0.256 beta^4 + 0.93 beta^8) (1 - (p2/p1)^(1/kappa))`.
///
/// `beta = d_o / d`. The power is `w = -exp_m1(ln_1p(-(p1 - p2) / p1) / kappa)`, so `p2 = p1`
/// gives exactly 1. Diameters in metres, pressures in pascals, `kappa` the isentropic exponent.
///
/// Stated range of ISO 5167-2, as recalled (the standard was not read; documented, not
/// checked, design point G4): `50 mm <= d <= 1000 mm`, `d_o >= 12.5 mm`,
/// `0.1 <= beta <= 0.75`, `p2/p1 >= 0.75`. The uncertainty of `C` stated by the standard is
/// not given here.
///
/// # Usage
///
/// Use for gas flow through an orifice plate; for a nozzle use `nozzle_expansibility`.
/// `d`, `d_o` in metres, `0 < d_o <= d`; `p1`, `p2` in Pa, `0 < p2 <= p1`; `kappa > 0`.
/// Recalled range: `p2 / p1 >= 0.75` and the plate ranges of [`orifice_coefficient`]
/// (not checked).
/// Common mistakes: gauge instead of absolute pressures, or passing the pressure
/// difference as `p2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d_o` or `d` is not finite or not greater than 0, or
/// `d_o > d` (`d_o`, then `d`); when `p1` or `p2` is not finite or not greater than 0; when
/// `p2 > p1` (`p2`); when `kappa` is not finite or not greater than 0. [`Error::NoValue`]
/// when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice_expansibility;
/// let eps = orifice_expansibility(0.1_f64, 0.05, 2.0e5, 1.8e5, 1.4).unwrap();
/// let b4 = 0.5_f64.powi(4);
/// let plain = 1.0 - (0.351 + 0.256 * b4 + 0.93 * b4 * b4) * (1.0 - 0.9_f64.powf(1.0 / 1.4));
/// assert!((eps - plain).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`nozzle_expansibility`](crate::nozzle_expansibility): the nozzle form.
/// - [`orifice_coefficient`]: the discharge coefficient of the same plate.
/// - [`mass_flow`](crate::mass_flow): takes this factor as `epsilon`.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_expansibility<T: Float>(d: T, d_o: T, p1: T, p2: T, kappa: T) -> Result<T, Error> {
    let plate = ratio("d_o", d_o, "d", d)?;
    check_positive("p1", p1)?;
    check_positive("p2", p2)?;
    if p2 > p1 {
        return Err(Error::InvalidInput {
            name: "p2",
            reason: "must not be larger than the upstream pressure",
        });
    }
    check_positive("kappa", kappa)?;
    let beta = plate.beta;
    let square = beta * beta;
    let fourth = square * square;
    let eighth = fourth * fourth;
    let u = (p1 - p2) / p1;
    let w = -((-u).ln_1p() / kappa).exp_m1();
    let poly = T::from_f64(0.351) + T::from_f64(0.256) * fourth + T::from_f64(0.93) * eighth;
    value(T::ONE - poly * w)
}

/// The permanent pressure loss of an orifice plate, `dp` the measured differential pressure:
/// `(sqrt(1 - beta^4 (1 - C^2)) - C beta^2) / (sqrt(...) + C beta^2) * dp`.
///
/// Computed as `om4 / (q + C beta^2)^2 * dp` with `q = sqrt(om4 + (C beta^2)^2)` and
/// `om4 = 1 - beta^4`, so a beta near 1 does not cancel. The loss is 0 when `d_o = d` or
/// `dp = 0`, and it is at most `dp`. Diameters in metres, `c` the discharge coefficient,
/// `dp` in pascals.
///
/// Stated range of ISO 5167-2, as recalled (the standard was not read; documented, not
/// checked, design point G4): `50 mm <= d <= 1000 mm`, `d_o >= 12.5 mm`,
/// `0.1 <= beta <= 0.75`. The uncertainty of `C` stated by the standard is not given here.
///
/// # Usage
///
/// Use for the permanent loss when you have the measured `dp`; for a loss coefficient
/// independent of the flow use `orifice_loss_coefficient`.
/// `d`, `d_o` in metres, `0 < d_o <= d`; `c > 0`; `dp >= 0` in Pa.
/// Recalled range: `0.1 <= beta <= 0.75` (not checked).
/// Common mistakes: taking the measured `dp` as the permanent loss, or giving `dp` in kPa
/// and reading the result as Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d_o` or `d` is not finite or not greater than 0, or
/// `d_o > d` (`d_o`, then `d`); when `c` is not finite or not greater than 0; when `dp` is
/// not finite or below 0. [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice_pressure_loss;
/// let loss = orifice_pressure_loss(0.1_f64, 0.05, 0.6, 1_000.0).unwrap();
/// let b2 = 0.25_f64;
/// let q = (1.0 - b2 * b2 * (1.0 - 0.6 * 0.6)).sqrt();
/// let plain = (q - 0.6 * b2) / (q + 0.6 * b2) * 1_000.0;
/// assert!((loss - plain).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`orifice_loss_coefficient`]: the same loss as a coefficient `K`.
/// - [`orifice_coefficient`]: gives the `c` argument.
/// - [`differential_pressure`](crate::differential_pressure): the `dp` of a mass flow.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_pressure_loss<T: Float>(d: T, d_o: T, c: T, dp: T) -> Result<T, Error> {
    let plate = ratio("d_o", d_o, "d", d)?;
    check_positive("c", c)?;
    check_non_negative("dp", dp)?;
    let (gap4, q, cb) = root_terms(c, plate);
    let sum = q + cb;
    value(gap4 / (sum * sum) * dp)
}

/// The loss coefficient of an orifice plate, referred to the velocity in the pipe `d`:
/// `K = (sqrt(1 - beta^4 (1 - C^2)) / (C beta^2) - 1)^2`.
///
/// Computed as `g = om4 / ((q + C beta^2) C beta^2)`, `K = g^2`, with the same `q` and
/// `om4 = 1 - beta^4` as [`orifice_pressure_loss`], so a beta near 1 does not cancel.
/// `d_o = d` gives exactly 0. Diameters in metres, `c` the discharge coefficient.
///
/// Stated range of ISO 5167-2, as recalled (the standard was not read; documented, not
/// checked, design point G4): `50 mm <= d <= 1000 mm`, `d_o >= 12.5 mm`,
/// `0.1 <= beta <= 0.75`. The uncertainty of `C` stated by the standard is not given here.
///
/// # Usage
///
/// Use to add the plate to a pipe system as a `K` on the pipe velocity; for the loss from
/// a measured `dp` use `orifice_pressure_loss`.
/// `d`, `d_o` in metres, `0 < d_o <= d`; `c > 0`.
/// Recalled range: `0.1 <= beta <= 0.75` (not checked).
/// Common mistakes: using `K` with the velocity in the orifice (it is the pipe velocity),
/// or passing a `K` as `c`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d_o` or `d` is not finite or not greater than 0, or
/// `d_o > d` (`d_o`, then `d`); when `c` is not finite or not greater than 0.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice_loss_coefficient;
/// let k = orifice_loss_coefficient(0.1_f64, 0.05, 0.6).unwrap();
/// let b2 = 0.25_f64;
/// let q = (1.0 - b2 * b2 * (1.0 - 0.6 * 0.6)).sqrt();
/// let plain = (q / (0.6 * b2) - 1.0).powi(2);
/// assert!((k - plain).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`orifice_pressure_loss`]: the loss in Pa from a measured `dp`.
/// - [`pressure_drop`](crate::pressure_drop): the loss in Pa of this `K`.
/// - [`change_k_basis`](crate::change_k_basis): `K` referred to another diameter.
/// - [`k_to_kv`](crate::k_to_kv): this `K` as a flow coefficient.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-2:2003, Measurement of fluid flow by means of pressure differential devices, Part 2: Orifice plates; standard not read; locator: missing; read: none.
/// - Reader-Harris, M. J. and Gallagher, J. E., the orifice plate discharge coefficient equation (paper); not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/orifice.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_loss_coefficient<T: Float>(d: T, d_o: T, c: T) -> Result<T, Error> {
    let plate = ratio("d_o", d_o, "d", d)?;
    check_positive("c", c)?;
    let (gap4, q, cb) = root_terms(c, plate);
    let g = gap4 / ((q + cb) * cb);
    value(g * g)
}

/// The discharge coefficient of a quarter-circle orifice at low Reynolds number (ISO 15377
/// equation, as recalled; the standard was not read): with `beta = d_o / d`,
/// `C = ((1.5084 beta - 1.16158) beta + 0.3309) beta + 0.73823`.
///
/// Diameters in metres. The stated range of the standard is documented, not checked.
///
/// # Usage
///
/// Use for a quarter-circle orifice at low Reynolds number, with finite pipe
/// diameter `d` and bore diameter `d_o` in metres satisfying `0 < d_o < d`.
/// The result is a dimensionless discharge coefficient; validity limits are not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d_o` or `d` is not finite or not greater than 0 (`d_o`,
/// then `d`), or when `d_o >= d` (`d_o`). [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_quarter_circle_coefficient;
/// let c = orifice_quarter_circle_coefficient(0.1_f64, 0.05).unwrap();
/// assert!((c - 0.8018).abs() < 1e-3);
/// ```
///
/// # See also
///
/// - [`orifice_coefficient`]: sharp-edged orifice discharge coefficient.
/// - [`orifice_loss_coefficient`]: convert a discharge coefficient to permanent loss.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 15377, Measurement of fluid flow by means of pressure-differential devices, orifice plates and nozzles; standard not read, equation recalled; locator: missing; read: none.
/// - fluids 1.3.1 (MIT), public function values only; source not read; locator: missing; read: none.
/// See `spec/orifice_more.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_quarter_circle_coefficient<T: Float>(d: T, d_o: T) -> Result<T, Error> {
    let plate = ratio("d_o", d_o, "d", d)?;
    if d_o >= d {
        return Err(Error::InvalidInput {
            name: "d_o",
            reason: "must be smaller than the pipe diameter",
        });
    }
    let beta = plate.beta;
    let c = ((T::from_f64(1.5084) * beta - T::from_f64(1.16158)) * beta + T::from_f64(0.3309))
        * beta
        + T::from_f64(0.73823);
    value(c)
}

/// The discharge coefficient of an orifice from its loss coefficient `k`, referred to the
/// velocity in the pipe `d` (the inverse of [`orifice_loss_coefficient`]):
/// `C = sqrt((1 - beta^4) / (beta^4 (k + 2 sqrt(k))))`, `beta = d_o / d`.
///
/// `1 - beta^4` is computed without cancellation, so a beta near 1 does not cancel. Diameters in
/// metres.
///
/// # Usage
///
/// Recover a dimensionless discharge coefficient from a finite positive permanent
/// loss coefficient `k` based on pipe velocity. Supply finite diameters in metres
/// satisfying `0 < d_o < d`. Use the same velocity basis as [`orifice_loss_coefficient`].
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d_o` or `d` is not finite or not greater than 0 (`d_o`,
/// then `d`), when `d_o >= d` (`d_o`), or when `k` is not finite or not greater than 0.
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_coefficient_from_loss;
/// let c = orifice_coefficient_from_loss(0.1_f64, 0.05, 10.0).unwrap();
/// assert!(c > 0.0 && c < 1.0);
/// ```
///
/// # See also
///
/// - [`orifice_loss_coefficient`]: the forward conversion from discharge to loss coefficient.
/// - [`orifice_pressure_loss`]: permanent pressure loss for an orifice.
///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 15377, Measurement of fluid flow by means of pressure-differential devices, orifice plates and nozzles; standard not read, equation recalled; locator: missing; read: none.
/// - fluids 1.3.1 (MIT), public function values only; source not read; locator: missing; read: none.
/// See `spec/orifice_more.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn orifice_coefficient_from_loss<T: Float>(d: T, d_o: T, k: T) -> Result<T, Error> {
    let plate = ratio("d_o", d_o, "d", d)?;
    if d_o >= d {
        return Err(Error::InvalidInput {
            name: "d_o",
            reason: "must be smaller than the pipe diameter",
        });
    }
    check_positive("k", k)?;
    let square = plate.beta * plate.beta;
    let fourth = square * square;
    let gap4 = plate.one_minus_pow(4);
    value((gap4 / (fourth * (k + T::TWO * k.sqrt()))).sqrt())
}
