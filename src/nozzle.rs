//! The nozzles of ISO 5167-3: the discharge coefficients of the ISA 1932 nozzle, the long
//! radius nozzle and the venturi nozzle, and the expansibility factor of a nozzle.
//!
//! Status: implemented. Row `NOZZLES-ISO-5167-3` writes this module and its test file
//! `tests/nozzle.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `d` (pipe) and `d_o` (throat) in one length
//! unit, `re_d` the Reynolds number of the pipe, pressures in Pa, `kappa` the isentropic
//! exponent.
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
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn isa_1932_nozzle_coefficient<T: Float>(d: T, d_o: T, re_d: T) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn long_radius_nozzle_coefficient<T: Float>(d: T, d_o: T, re_d: T) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn venturi_nozzle_coefficient<T: Float>(d: T, d_o: T) -> Result<T, Error>
//! ///
/// # Precision
///
/// Computes in the caller's `Float` type: `f32` arithmetic for `f32`, `f64` for `f64`.
/// Decimal coefficients are converted with `T::from_f64`; this is not an f64 evaluation
/// followed by a single rounding. Transcendental operations use the type's `libm` functions.
///
/// # Sources
///
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn nozzle_expansibility<T: Float>(d: T, d_o: T, p1: T, p2: T, kappa: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/nozzle.yaml` | the four functions above | `values.tsv isa_1932_nozzle_coefficient` and the other names |
//!
//! Input rules (checked first, in the order of the signature): the diameters by
//! `crate::error::ratio("d_o", d_o, "d", d)` (each finite and `> 0`, `d_o <= d`); every
//! function also needs `d_o < d` (else `InvalidInput` `d_o`); `re_d`, `p1`, `p2`
//! finite and `> 0`; `p2 <= p1` (else `InvalidInput` `p2`); `kappa` finite and `> 1`. A
//! result that is not finite is `Error::NoValue`. The stated ranges of ISO 5167-3 are
//! documented, not checked (design point G4).
//!
//! Method (design point G8 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `b = d_o / d`,
//! `om_4 = Ratio::one_minus_pow(4)`, `b2 = b * b`, `b4 = b2 * b2`. Constants are
//! `T::from_f64` of the decimal literals; non-integer powers by powf.
//!
//! ```text
//! isa_1932_nozzle_coefficient:    C = 0.9900 - 0.2262 b^4.1 - (0.00175 b2 - 0.0033 b^4.15) (1e6 / re_d)^1.15
//! long_radius_nozzle_coefficient: C = 0.9965 - 0.00653 sqrt((b * 1e6) / re_d)
//! venturi_nozzle_coefficient:     C = 0.9858 - 0.196 b^4.5
//! nozzle_expansibility:  p2 == p1 gives exactly 1;  else
//!   u = (p1 - p2) / p1;  t = ln_1p(-u)          (t = ln(p2 / p1), u = 1 - p2 / p1)
//!   g = exp(2 t / kappa)                         (= (p2/p1)^(2/kappa))
//!   w = -exp_m1(t (kappa - 1) / kappa)           (= 1 - (p2/p1)^((kappa-1)/kappa))
//!   eps = sqrt( (kappa g / (kappa - 1)) * (om_4 / (1 - b4 g)) * (w / u) )
//! ```
//!
//! The quotient `w / u` is the stable form of `(1 - tau^((k-1)/k)) / (1 - tau)`: the
//! fixtures have rows with `p2 / p1 = 1 - 1e-10`, where the plain form loses most bits.

use crate::error::{Error, Ratio, check_positive, ratio, value};
use crate::float::Float;

/// The discharge coefficient of an ISA 1932 nozzle: `C = 0.9900 - 0.2262 beta^4.1 -
/// (0.00175 beta^2 - 0.0033 beta^4.15) (1e6 / Re_D)^1.15`, with `beta = d_o / d`.
///
/// Diameters in any one length unit. `re_d` is the pipe Reynolds number `Re_D`.
///
/// Checked in signature order: `d` and `d_o` each finite and `> 0` with `d_o < d`
/// (else [`Error::InvalidInput`] `d_o`, or `d` when only the pipe diameter fails);
/// `re_d` finite and `> 0`.
///
/// Stated range (spec `range_note`; the standard was not read; documented, not checked,
/// design point G4): `0.3 <= beta <= 0.8` and `2e4 <= Re_D <= 1e7`.
///
/// # Usage
///
/// Use for an ISA 1932 nozzle; for the other nozzle shapes see the links below.
/// `d` (pipe) and `d_o` (throat) in one length unit, `0 < d_o < d`; `re_d > 0`.
/// Recalled range: `0.3 <= beta <= 0.8`, `2e4 <= re_d <= 1e7` (not checked).
/// Common mistakes: passing the throat Reynolds number instead of the pipe one, or `d`
/// and `d_o` in different units.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d_o`, then `d`, then `d_o` again when `d_o >= d`, then
/// `re_d`); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::isa_1932_nozzle_coefficient;
/// let c = isa_1932_nozzle_coefficient(1.0_f64, 0.5, 1.0e6).unwrap();
/// assert!((c - 0.976_557_628_990_061_8).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`long_radius_nozzle_coefficient`]: the long radius nozzle.
/// - [`venturi_nozzle_coefficient`]: the venturi nozzle, with no Reynolds number.
/// - [`nozzle_expansibility`]: the gas correction of a nozzle.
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
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn isa_1932_nozzle_coefficient<T: Float>(d: T, d_o: T, re_d: T) -> Result<T, Error> {
    let beta = strict_throat(d, d_o)?.beta;
    check_positive("re_d", re_d)?;
    let b2 = beta * beta;
    let slope = T::from_f64(0.00175) * b2 - T::from_f64(0.0033) * beta.powf(T::from_f64(4.15));
    let correction = slope * (T::from_f64(1e6) / re_d).powf(T::from_f64(1.15));
    value(T::from_f64(0.9900) - T::from_f64(0.2262) * beta.powf(T::from_f64(4.1)) - correction)
}

/// The discharge coefficient of a long radius nozzle:
/// `C = 0.9965 - 0.00653 sqrt((beta * 1e6) / Re_D)`, with `beta = d_o / d`.
///
/// Diameters in any one length unit. `re_d` is the pipe Reynolds number `Re_D`.
///
/// Checked in signature order: `d` and `d_o` each finite and `> 0` with `d_o < d`
/// (else [`Error::InvalidInput`] `d_o`, or `d` when only the pipe diameter fails);
/// `re_d` finite and `> 0`.
///
/// Stated range (spec `range_note`; the standard was not read; documented, not checked,
/// design point G4): `0.2 <= beta <= 0.8` and `1e4 <= Re_D <= 1e7`.
///
/// # Usage
///
/// Use for a long radius nozzle; for the other nozzle shapes see the links below.
/// `d` (pipe) and `d_o` (throat) in one length unit, `0 < d_o < d`; `re_d > 0`.
/// Recalled range: `0.2 <= beta <= 0.8`, `1e4 <= re_d <= 1e7` (not checked).
/// Common mistakes: passing the throat Reynolds number instead of the pipe one, or
/// `d_o == d`, which is an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d_o`, then `d`, then `d_o` again when `d_o >= d`, then
/// `re_d`); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::long_radius_nozzle_coefficient;
/// let c = long_radius_nozzle_coefficient(1.0_f64, 0.5, 1.0e6).unwrap();
/// assert!((c - 0.991_882_592_718_851_9).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`isa_1932_nozzle_coefficient`]: the ISA 1932 nozzle.
/// - [`venturi_nozzle_coefficient`]: the venturi nozzle, with no Reynolds number.
/// - [`nozzle_expansibility`]: the gas correction of a nozzle.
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
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn long_radius_nozzle_coefficient<T: Float>(d: T, d_o: T, re_d: T) -> Result<T, Error> {
    let beta = strict_throat(d, d_o)?.beta;
    check_positive("re_d", re_d)?;
    let root = (beta * T::from_f64(1e6) / re_d).sqrt();
    value(T::from_f64(0.9965) - T::from_f64(0.00653) * root)
}

/// The discharge coefficient of a venturi nozzle: `C = 0.9858 - 0.196 beta^4.5`, with
/// `beta = d_o / d`. The coefficient does not depend on the Reynolds number.
///
/// Diameters in any one length unit. Checked in signature order: `d` and `d_o` each finite
/// and `> 0` with `d_o < d` (else [`Error::InvalidInput`] `d_o`, or `d` when only the pipe
/// diameter fails).
///
/// Stated range (spec `range_note`; the standard was not read; documented, not checked,
/// design point G4): `0.316 <= beta <= 0.775` and `1.5e5 <= Re_D <= 2e6`.
///
/// # Usage
///
/// Use for a venturi nozzle; for the other nozzle shapes see the links below.
/// `d` (pipe) and `d_o` (throat) in one length unit, `0 < d_o < d`.
/// Recalled range: `0.316 <= beta <= 0.775`, `1.5e5 <= re_d <= 2e6` (not checked).
/// Common mistakes: expecting a Reynolds number argument (there is none, so check the
/// range of the flow yourself), or `d_o == d`, which is an error.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d_o`, then `d`, then `d_o` again when `d_o >= d`);
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::venturi_nozzle_coefficient;
/// let c = venturi_nozzle_coefficient(1.0_f64, 0.5).unwrap();
/// assert!((c - 0.977_137_941_930_464_8).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`isa_1932_nozzle_coefficient`]: the ISA 1932 nozzle, depends on `Re_D`.
/// - [`long_radius_nozzle_coefficient`]: the long radius nozzle, depends on `Re_D`.
/// - [`nozzle_expansibility`]: the gas correction of a nozzle.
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
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn venturi_nozzle_coefficient<T: Float>(d: T, d_o: T) -> Result<T, Error> {
    let beta = strict_throat(d, d_o)?.beta;
    value(T::from_f64(0.9858) - T::from_f64(0.196) * beta.powf(T::from_f64(4.5)))
}

/// The expansibility factor of a nozzle. `p2 == p1` returns exactly 1. Otherwise, with
/// `beta = d_o / d`, `u = (p1 - p2) / p1`, `t = ln(1 - u)`, `g = exp(2 t / kappa)` and
/// `w = 1 - exp(t (kappa - 1) / kappa)`:
///
/// ```text
/// eps = sqrt( (kappa g / (kappa - 1)) * ((1 - beta^4) / (1 - beta^4 g)) * (w / u) )
/// ```
///
/// `w / u` is the stable form of `(1 - (p2/p1)^((kappa-1)/kappa)) / (1 - p2/p1)`.
/// `1 - beta^4` comes from `Ratio::one_minus_pow(4)`. Pressures are in any one pressure
/// unit. `kappa` is the isentropic exponent.
///
/// Checked in signature order: `d` and `d_o` each finite and `> 0` with `d_o < d`; `p1` and
/// `p2` finite and `> 0` with `p2 <= p1`; `kappa` finite and `> 1`.
///
/// Stated range (spec `range_note`; the standard was not read; documented, not checked,
/// design point G4): `p2 / p1 >= 0.75`.
///
/// # Usage
///
/// Use for gas flow through a nozzle; for an orifice plate use `orifice_expansibility`.
/// `d`, `d_o` in one length unit, `0 < d_o < d`; `p1` (upstream), `p2` (downstream) in
/// one pressure unit, `0 < p2 <= p1`; `kappa > 1`.
/// Recalled range: `p2 / p1 >= 0.75` (not checked).
/// Common mistakes: gauge instead of absolute pressures, or passing the pressure
/// difference as `p2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d_o`, then `d`, then `d_o` again when `d_o >= d`, then `p1`,
/// `p2` when it is not positive or when `p2 > p1`, then `kappa`); [`Error::NoValue`] when
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle_expansibility;
/// let eps = nozzle_expansibility(0.1_f64, 0.05, 1.0e5, 0.9e5, 1.4).unwrap();
/// // The plain textbook form of the same formula.
/// let (tau, b4, k) = (0.9_f64, 0.5_f64.powi(4), 1.4_f64);
/// let g = tau.powf(2.0 / k);
/// let w = 1.0 - tau.powf((k - 1.0) / k);
/// let plain = (k * g / (k - 1.0) * (1.0 - b4) / (1.0 - b4 * g) * w / (1.0 - tau)).sqrt();
/// assert!((eps - plain).abs() < 1e-12);
/// ```
///
/// # See also
///
/// - [`orifice_expansibility`](crate::orifice_expansibility): the orifice plate form.
/// - [`isa_1932_nozzle_coefficient`]: a discharge coefficient to use with it.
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
/// - ISO 5167-3:2003, Part 3: Nozzles and Venturi nozzles; standard not read; locator: missing; read: none.
/// - fluids (Caleb Bell), version 1.3.1, MIT; called for route X values only; its source was not read; locator: missing; read: none.
/// See `spec/nozzle.yaml` for validation routes and the checked domain versus recalled validity ranges.
pub fn nozzle_expansibility<T: Float>(d: T, d_o: T, p1: T, p2: T, kappa: T) -> Result<T, Error> {
    let throat = strict_throat(d, d_o)?;
    check_positive("p1", p1)?;
    check_positive("p2", p2)?;
    if p2 > p1 {
        return Err(Error::InvalidInput {
            name: "p2",
            reason: "must not be larger than p1",
        });
    }
    if !(kappa.is_finite() && kappa > T::ONE) {
        return Err(Error::InvalidInput {
            name: "kappa",
            reason: "must be finite and greater than 1",
        });
    }
    // Equal pressures: the quotient w/u is 0/0, so return 1 before the division.
    if (p1 - p2).abs() <= T::ZERO {
        return value(T::ONE);
    }
    let beta = throat.beta;
    let b2 = beta * beta;
    let b4 = b2 * b2;
    let om_4 = throat.one_minus_pow(4);
    let u = (p1 - p2) / p1;
    let t = (-u).ln_1p();
    let g = (T::TWO * t / kappa).exp();
    let w = -(t * (kappa - T::ONE) / kappa).exp_m1();
    let frac = om_4 / (T::ONE - b4 * g);
    value((kappa * g / (kappa - T::ONE) * frac * (w / u)).sqrt())
}

/// Diameters of a nozzle: each finite and `> 0`, and `d_o < d`.
///
/// `ratio` already rejects `d_o > d`. The second check rejects `d_o == d`, which the ratio
/// allows.
fn strict_throat<T: Float>(d: T, d_o: T) -> Result<Ratio<T>, Error> {
    let got = ratio("d_o", d_o, "d", d)?;
    if d_o >= d {
        return Err(Error::InvalidInput {
            name: "d_o",
            reason: "must be smaller than the pipe diameter",
        });
    }
    Ok(got)
}
