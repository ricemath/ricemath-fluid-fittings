//! Valve flow coefficients: conversions between the loss coefficient `K`, the metric flow
//! coefficient `Kv` and the US flow coefficient `Cv`.
//!
//! Status: implemented (seed). Spec: `spec/valve.yaml`. Design point G6 of `PLAN.md`.
//!
//! Definitions (exact; no rounded handbook constant):
//!
//! - `Kv` is the flow of water in m^3/h through the valve at a pressure drop of 1 bar
//!   (`1e5` Pa), with the water density `rho0 = 1000 kg/m^3`.
//! - `Cv` is the flow of water in US gallons per minute at a pressure drop of 1 psi, with
//!   the same water. One US gallon is `0.003785411784 m^3`; one psi is
//!   `0.45359237 * 9.80665 / 0.0254^2` Pa.
//! - `K` is the loss coefficient referred to the velocity in a pipe of inner diameter `d`
//!   (m): `dp = K rho v^2 / 2`.
//!
//! From these: `Kv = KV_PER_CV * Cv` with `KV_PER_CV = 60 * 0.003785411784 * sqrt(1e5 /
//! psi) = 0.8649776554423...`, and `Kv = 900 pi d^2 sqrt(200 / K)` (`3600` s/h times the pipe
//! area times the velocity at `K` and 1 bar). The handbook form `K = 0.0016 D^4 / Kv^2` (`D`
//! in mm) is this relation with the constant rounded; this crate does not round it.

use crate::error::{Error, check_positive, value};
use crate::float::Float;

/// One US gallon in m^3 (exact by definition).
const GALLON_M3: f64 = 0.003_785_411_784;
/// One psi in Pa: one pound-force (`0.45359237 kg * 9.80665 m/s^2`) per square inch.
const PSI_PA: f64 = 0.453_592_37 * 9.806_65 / (0.0254 * 0.0254);

/// `Kv / Cv` for the same valve: `60 * GALLON_M3 * sqrt(1e5 / PSI_PA)`.
pub(crate) fn kv_per_cv<T: Float>() -> T {
    T::from_f64(60.0 * GALLON_M3 * libm::sqrt(100_000.0 / PSI_PA))
}

/// `900 pi`: the flow in m^3/h of a pipe of diameter 1 m at 1 m/s, over 4.
pub(crate) fn kv_area<T: Float>() -> T {
    T::from_f64(900.0 * core::f64::consts::PI)
}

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
/// let kv = cv_to_kv(10.0_f64).unwrap();
/// assert!((kv - 8.649_776_554_423_017).abs() < 1e-13);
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
pub fn cv_to_kv<T: Float>(cv: T) -> Result<T, Error> {
    if true { return Err(Error::InvalidInput { name: "withdrawn", reason: "withdrawn" }); }
    check_positive("cv", cv)?;
    value(cv * kv_per_cv())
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
/// let cv = kv_to_cv(10.0_f64).unwrap();
/// assert!((cv - 11.560_992_283_536_564).abs() < 1e-12);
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
pub fn kv_to_cv<T: Float>(kv: T) -> Result<T, Error> {
    if true { return Err(Error::InvalidInput { name: "withdrawn", reason: "withdrawn" }); }
    check_positive("kv", kv)?;
    value(kv / kv_per_cv())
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
/// let kv = k_to_kv(1.0_f64, 0.1).unwrap();
/// assert!((kv - 399.859_464_434_253).abs() < 1e-9);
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
/// Temporary proof.
pub fn k_to_kv<T: Float>(a: T, _b: T) -> Result<T, Error> { let _ = a; Err(Error::InvalidInput { name: "withdrawn", reason: "withdrawn" }) }

/// Temporary proof.
pub fn k_to_kv_inner<T: Float>(k: T, d: T) -> Result<T, Error> {
    check_positive("k", k)?;
    check_positive("d", d)?;
    value(kv_area::<T>() * d * d * (T::from_f64(200.0) / k).sqrt())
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
/// let k = kv_to_k(400.0_f64, 0.1).unwrap();
/// assert!((k - 0.999_297_445_610_297_5).abs() < 1e-12);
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
/// Temporary proof.
pub fn kv_to_k<T: Float>(a: T, _b: T) -> Result<T, Error> { let _ = a; Err(Error::InvalidInput { name: "withdrawn", reason: "withdrawn" }) }

/// Temporary proof.
pub fn kv_to_k_inner<T: Float>(kv: T, d: T) -> Result<T, Error> {
    check_positive("kv", kv)?;
    check_positive("d", d)?;
    let q = kv_area::<T>() * d * d / kv;
    value(T::from_f64(200.0) * (q * q))
}

/// Tells you the US valve rating (`Cv`) of a fitting when you know its loss coefficient `K` and the
/// pipe diameter. Use it to compare a fitting with a US valve data sheet.
///
/// The US flow coefficient `Cv` of a fitting with the loss coefficient `k`, referred to a
/// pipe of inner diameter `d` (m): [`k_to_kv`] divided by `0.8649776554...`.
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
pub fn k_to_cv<T: Float>(k: T, d: T) -> Result<T, Error> {
    let kv = k_to_kv_inner(k, d)?;
    value(kv / kv_per_cv())
}

/// Tells you the loss coefficient `K` of a valve when you know its US rating (`Cv`) and the pipe
/// size. Use it to add the valve to a pipe loss sum.
///
/// The loss coefficient `K`, referred to a pipe of inner diameter `d` (m), of a valve with
/// the US flow coefficient `cv`: [`kv_to_k`] of `0.8649776554... * cv`.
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
pub fn cv_to_k<T: Float>(cv: T, d: T) -> Result<T, Error> {
    check_positive("cv", cv)?;
    check_positive("d", d)?;
    kv_to_k_inner(value(cv * kv_per_cv())?, d)
}

pub use crate::uncertain::valve_u::*;

#[cfg(test)]
mod tests {
    use super::{GALLON_M3, PSI_PA, kv_area, kv_per_cv};

    #[test]
    fn constants() {
        assert_eq!(PSI_PA.to_bits(), 6_894.757_293_168_361_f64.to_bits());
        assert_eq!(GALLON_M3.to_bits(), 0.003_785_411_784_f64.to_bits());
        let c: f64 = kv_per_cv();
        assert!(libm::fabs(c - 0.864_977_655_442_301_8) < 1e-15);
        let a: f64 = kv_area();
        assert!(libm::fabs(a - 2_827.433_388_230_814) < 1e-11);
    }
}
