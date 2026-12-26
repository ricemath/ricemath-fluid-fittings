//! Valve flow coefficients: conversions between the loss coefficient `K`, the metric flow
//! coefficient `Kv` and the US flow coefficient `Cv`.
//!
//! Status: implemented (seed). Spec: `spec/valve.yaml`. Design point G6 of `PLAN.md`.
//!
//! `cv_to_k` and `k_to_cv` stay. The four functions `cv_to_kv`, `kv_to_cv`, `k_to_kv` and
//! `kv_to_k` are withdrawn (see `docs/WITHDRAWN.md`): each call returns an error.
//!
//! Definitions used by the two that stay:
//!
//! - `Cv` is the flow of water in US gallons per minute at a pressure drop of 1 psi. One US
//!   gallon is `0.003785411784 m^3`; one psi is `0.45359237 * 9.80665 / 0.0254^2` Pa.
//! - `K` is the loss coefficient referred to the velocity in a pipe of inner diameter `d`
//!   (m): `dp = K rho v^2 / 2`.
//!
//! From these, with `v = Cv (gal/min) / (pi d^2 / 4)`, `dp` = 1 psi and the water density
//! `rho = 1000 kg/m^3`: `K = 2 dp / (rho v^2)`. The density is 1000 kg/m^3. NASA KSC-STD-Z-0017
//! Eq. 1 prints `890.3 d^4 / Cv^2` (`d` in inch); that is 0.09 % higher than this relation.

use crate::error::{Error, check_positive, value, withdrawn};
use crate::float::Float;

/// One US gallon in m^3 (exact by definition).
const GALLON_M3: f64 = 0.003_785_411_784;
/// One psi in Pa: one pound-force (`0.45359237 kg * 9.80665 m/s^2`) per square inch.
const PSI_PA: f64 = 0.453_592_37 * 9.806_65 / (0.0254 * 0.0254);

/// Water density in kg/m^3 used to define the loss coefficient of a `Cv`.
const RHO_WATER: f64 = 1000.0;
/// One US gallon per minute in m^3/s.
const GPM_M3S: f64 = GALLON_M3 / 60.0;

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// Changes a US valve rating (`Cv`) into the metric rating (`Kv`). Use it when a data sheet gives
/// `Cv` and your design uses `Kv`.
///
/// The metric flow coefficient `Kv` (m^3/h at 1 bar) of a valve with the US flow
/// coefficient `cv` (US gal/min at 1 psi): `Kv = 0.8649776554... * Cv`.
///
/// # Usage
///
/// Use to convert a US data sheet value; for a loss coefficient use `cv_to_k`.
/// `cv` in US gal/min at 1 psi, finite and `> 0`; the result is in m^3/h at 1 bar.
/// Common mistakes: passing a `Kv` as `cv`, or `0` for a closed valve (an error).
///
/// # Errors
///
/// [`Error::InvalidInput`] (`cv`) when `cv` is not finite or not greater than 0;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::cv_to_kv;
/// // Withdrawn: the call returns an error.
/// assert!(cv_to_kv(10.0_f64).is_err());
/// ```
///
/// # How it fits
///
/// Use [`kv_to_cv`] to go back. To use the valve in a pipe loss sum, call
/// [`cv_to_k`] with the pipe diameter. Method: see [flow
/// coefficient](https://en.wikipedia.org/wiki/Flow_coefficient).
///
/// # See also
///
/// - [`kv_to_cv`]: the inverse.
/// - [`cv_to_k`]: the loss coefficient in a pipe.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definitions of the flow coefficients Kv and Cv and of the US gallon and the psi (exact units); IEC 60534-2-1 (control valve sizing), named for the Kv definition; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/valve.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// closed; withdrawn (docs/WITHDRAWN.md).
pub fn cv_to_kv<T: Float>(cv: T) -> Result<T, Error> {
    let _ = (cv,);
    Err(withdrawn())
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// Changes a metric valve rating (`Kv`) into the US rating (`Cv`). Use it when a data sheet gives
/// `Kv` and your design uses `Cv`.
///
/// The US flow coefficient `Cv` of a valve with the metric flow coefficient `kv`:
/// `Cv = Kv / 0.8649776554...`.
///
/// # Usage
///
/// Use to convert a metric value to US units; for a loss coefficient use `kv_to_k`.
/// `kv` in m^3/h at 1 bar, finite and `> 0`; the result is in US gal/min at 1 psi.
/// Common mistakes: passing a `Cv` as `kv`, or a flow in L/min instead of m^3/h.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`kv`) when `kv` is not finite or not greater than 0;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::kv_to_cv;
/// // Withdrawn: the call returns an error.
/// assert!(kv_to_cv(10.0_f64).is_err());
/// ```
///
/// # How it fits
///
/// Use [`cv_to_kv`] to go the other way. To use the valve in a pipe loss sum, call
/// [`kv_to_k`] with the pipe diameter. Method: see [flow
/// coefficient](https://en.wikipedia.org/wiki/Flow_coefficient).
///
/// # See also
///
/// - [`cv_to_kv`]: the inverse.
/// - [`kv_to_k`]: the loss coefficient in a pipe.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definitions of the flow coefficients Kv and Cv and of the US gallon and the psi (exact units); IEC 60534-2-1 (control valve sizing), named for the Kv definition; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/valve.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// closed; withdrawn (docs/WITHDRAWN.md).
pub fn kv_to_cv<T: Float>(kv: T) -> Result<T, Error> {
    let _ = (kv,);
    Err(withdrawn())
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// Tells you the metric valve rating (`Kv`) of a fitting when you know its loss coefficient `K` and
/// the pipe diameter. Use it to compare a fitting with a valve data sheet.
///
/// The metric flow coefficient `Kv` of a fitting with the loss coefficient `k`, referred to
/// a pipe of inner diameter `d` (m): `Kv = 900 pi d^2 sqrt(200 / K)`.
///
/// Order of operations: `((900 pi * d) * d) * sqrt(200 / k)`.
///
/// # Usage
///
/// Use to turn a fitting's `K` into a metric flow coefficient; for `Cv` use `k_to_cv`.
/// `k > 0`, `d` in metres and `> 0`, both finite; the result is in m^3/h at 1 bar.
/// Common mistakes: `d` in mm, or a `K` referred to another diameter than `d`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k`, then `d`) when an argument is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::k_to_kv;
/// // Withdrawn: the call returns an error.
/// assert!(k_to_kv(1.0_f64, 0.1).is_err());
/// ```
///
/// # How it fits
///
/// Use [`kv_to_k`] to go back. For the US rating, use [`k_to_cv`].
/// K itself comes from the fitting functions, for example [`bend_rounded`](crate::bend_rounded) or
/// [`expansion_sudden`](crate::expansion_sudden). Method: see [flow
/// coefficient](https://en.wikipedia.org/wiki/Flow_coefficient).
///
/// # See also
///
/// - [`kv_to_k`]: the inverse.
/// - [`k_to_cv`]: the same in US units.
/// - [`change_k_basis`](crate::change_k_basis): refer `K` to `d` first.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definitions of the flow coefficients Kv and Cv and of the US gallon and the psi (exact units); IEC 60534-2-1 (control valve sizing), named for the Kv definition; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/valve.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// closed; withdrawn (docs/WITHDRAWN.md).
pub fn k_to_kv<T: Float>(k: T, d: T) -> Result<T, Error> {
    let _ = (k, d);
    Err(withdrawn())
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv; see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// Tells you the loss coefficient `K` of a valve when you know its metric rating (`Kv`) and the
/// pipe size. Use it to add the valve to a pipe loss sum.
///
/// The loss coefficient `K`, referred to a pipe of inner diameter `d` (m), of a valve with
/// the metric flow coefficient `kv`: `K = 200 (900 pi d^2 / Kv)^2`.
///
/// Order of operations: `q = ((900 pi * d) * d) / kv`, then `200 * (q * q)`.
///
/// # Usage
///
/// Use to put a valve's `Kv` into a pipe calculation; for a `Cv` use `cv_to_k`.
/// `kv` in m^3/h at 1 bar, `d` in metres, both finite and `> 0`.
/// Common mistakes: `d` in mm, or using `K` with the velocity of another diameter.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`kv`, then `d`) when an argument is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::kv_to_k;
/// // Withdrawn: the call returns an error.
/// assert!(kv_to_k(400.0_f64, 0.1).is_err());
/// ```
///
/// # How it fits
///
/// Give the K to [`pressure_drop`](crate::pressure_drop) to get the pressure loss in pascals. For a
/// US rating, use [`cv_to_k`]. To refer the K to another pipe, use
/// [`change_k_basis`](crate::change_k_basis). Method: see [flow
/// coefficient](https://en.wikipedia.org/wiki/Flow_coefficient).
///
/// # See also
///
/// - [`k_to_kv`]: the inverse.
/// - [`cv_to_k`]: the same from a `Cv`.
/// - [`pressure_drop`](crate::pressure_drop): the pressure drop of this `K`.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definitions of the flow coefficients Kv and Cv and of the US gallon and the psi (exact units); IEC 60534-2-1 (control valve sizing), named for the Kv definition; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/valve.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// closed; withdrawn (docs/WITHDRAWN.md).
pub fn kv_to_k<T: Float>(kv: T, d: T) -> Result<T, Error> {
    let _ = (kv, d);
    Err(withdrawn())
}

/// Tells you the US valve rating (`Cv`) of a fitting when you know its loss coefficient `K` and the
/// pipe diameter. Use it to compare a fitting with a US valve data sheet.
///
/// The US flow coefficient `Cv` of a fitting with the loss coefficient `k`, referred to a
/// pipe of inner diameter `d` (m): `Cv = v A / (1 gal/min)` with `v = sqrt(2 dp / (rho K))`,
/// `dp` = 1 psi, `rho` = 1000 kg/m^3 and `A = pi d^2 / 4`.
///
/// # Usage
///
/// Use to turn a fitting's `K` into a US flow coefficient; for `Kv` use `k_to_kv`.
/// `k > 0`, `d` in metres and `> 0`, both finite; the result is in US gal/min at 1 psi.
/// Common mistakes: `d` in inches or mm, or a `K` referred to another diameter than `d`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k`, then `d`) when an argument is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::k_to_cv;
/// let cv = k_to_cv(1.0_f64, 0.1).unwrap();
/// assert!((cv - 462.277_218_282_346_3).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// Use [`cv_to_k`] to go back. For the metric rating, use
/// [`k_to_kv`]. Method: see [flow
/// coefficient](https://en.wikipedia.org/wiki/Flow_coefficient).
///
/// # See also
///
/// - [`cv_to_k`]: the inverse.
/// - [`k_to_kv`]: the same in metric units.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definitions of the flow coefficients Kv and Cv and of the US gallon and the psi (exact units); IEC 60534-2-1 (control valve sizing), named for the Kv definition; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/valve.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// NASA (2014), KSC-STD-Z-0017: eq. 1, p. 19; formula; read directly. Method: docs/methods/valve.md#k_to_cv. Status: complete.
pub fn k_to_cv<T: Float>(k: T, d: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_positive("d", d)?;
    let v = (T::from_f64(2.0 * PSI_PA / RHO_WATER) / k).sqrt();
    value(v * (T::PI * T::from_f64(0.25) * d * d) / T::from_f64(GPM_M3S))
}

/// Tells you the loss coefficient `K` of a valve when you know its US rating (`Cv`) and the pipe
/// size. Use it to add the valve to a pipe loss sum.
///
/// The loss coefficient `K`, referred to a pipe of inner diameter `d` (m), of a valve with
/// the US flow coefficient `cv`: `K = 2 dp / (rho v^2)` with `v = cv (gal/min) / (pi d^2 / 4)`,
/// `dp` = 1 psi and `rho` = 1000 kg/m^3.
///
/// # Usage
///
/// Use to put a valve's `Cv` into a pipe calculation; for a `Kv` use `kv_to_k`.
/// `cv` in US gal/min at 1 psi, `d` in metres, both finite and `> 0`.
/// Common mistakes: `d` in inches, or passing a `Kv` as `cv`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`cv`, then `d`) when an argument is not finite or not greater
/// than 0; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::cv_to_k;
/// let k = cv_to_k(462.0_f64, 0.1).unwrap();
/// assert!((k - 1.001_200_439_191_843_9).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Give the K to [`pressure_drop`](crate::pressure_drop) to get the pressure loss in pascals. For a
/// metric rating, use [`kv_to_k`]. Method: see [flow
/// coefficient](https://en.wikipedia.org/wiki/Flow_coefficient).
///
/// # See also
///
/// - [`k_to_cv`]: the inverse.
/// - [`kv_to_k`]: the same from a `Kv`.
/// - [`pressure_drop`](crate::pressure_drop): the pressure drop of this `K`.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definitions of the flow coefficients Kv and Cv and of the US gallon and the psi (exact units); IEC 60534-2-1 (control valve sizing), named for the Kv definition; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/valve.yaml` for validation routes and domain versus recalled validity ranges.
/// # References
///
/// NASA (2014), KSC-STD-Z-0017: eq. 1, p. 19; formula; read directly. Method: docs/methods/valve.md#cv_to_k. Status: complete.
pub fn cv_to_k<T: Float>(cv: T, d: T) -> Result<T, Error> {
    check_positive("cv", cv)?;
    check_positive("d", d)?;
    let v = cv * T::from_f64(GPM_M3S) / (T::PI * T::from_f64(0.25) * d * d);
    value(T::from_f64(2.0 * PSI_PA / RHO_WATER) / (v * v))
}

pub use crate::uncertain::valve_u::*;

#[cfg(test)]
mod tests {
    use super::{GALLON_M3, GPM_M3S, PSI_PA};

    #[test]
    fn constants() {
        assert_eq!(PSI_PA.to_bits(), 6_894.757_293_168_361_f64.to_bits());
        assert_eq!(GALLON_M3.to_bits(), 0.003_785_411_784_f64.to_bits());
        assert!(libm::fabs(GPM_M3S - 6.309_019_64e-5) < 1e-12);
    }
}
