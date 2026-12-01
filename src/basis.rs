//! The basis of a loss coefficient: the change of the reference diameter, and the pressure
//! drop of a coefficient at a velocity.
//!
//! Status: implemented (seed). Spec: `spec/basis.yaml`. Design point G6 of `PLAN.md`.
//!
//! A loss coefficient `K` is referred to the velocity `v` in one cross-section:
//! `dp = K rho v^2 / 2`. The same pressure drop referred to a pipe of diameter `d2` instead of
//! `d1` (same volume flow, so `v2 = v1 (d1 / d2)^2`) gives `K2 = K1 (d2 / d1)^4`.

use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;

/// The loss coefficient referred to the diameter `d2`, of a coefficient `k1` referred to the
/// diameter `d1`: `K2 = K1 (d2 / d1)^4`.
///
/// Order of operations: `r = d2 / d1`, `s = r * r`, `k1 * (s * s)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k1` when not finite or below 0; `d1`, `d2` when not finite or
/// not greater than 0); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// let k2 = ricemath_fluid_fittings::basis::change_k_basis(1.0_f64, 0.1, 0.2).unwrap();
/// assert_eq!(k2, 16.0);
/// ```
pub fn change_k_basis<T: Float>(k1: T, d1: T, d2: T) -> Result<T, Error> {
    check_non_negative("k1", k1)?;
    check_positive("d1", d1)?;
    check_positive("d2", d2)?;
    let r = d2 / d1;
    let s = r * r;
    value(k1 * (s * s))
}

/// The pressure drop (Pa) of a loss coefficient `k` at the density `rho` (kg/m^3) and the
/// velocity `v` (m/s): `dp = K rho v^2 / 2`.
///
/// Order of operations: `((k * rho) * (v * v)) * 0.5`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k` when not finite or below 0, `rho` when not finite or not
/// greater than 0, `v` when not finite); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// let dp = ricemath_fluid_fittings::basis::pressure_drop(0.5_f64, 1000.0, 2.0).unwrap();
/// assert_eq!(dp, 1000.0);
/// ```
pub fn pressure_drop<T: Float>(k: T, rho: T, v: T) -> Result<T, Error> {
    check_non_negative("k", k)?;
    check_positive("rho", rho)?;
    check_finite("v", v)?;
    value(k * rho * (v * v) * T::HALF)
}

/// The loss coefficient of a pressure drop `dp` (Pa) at the density `rho` (kg/m^3) and the
/// velocity `v` (m/s): `K = 2 dp / (rho v^2)`.
///
/// Order of operations: `(dp * 2) / (rho * (v * v))`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`dp` when not finite or below 0, `rho` when not finite or not
/// greater than 0, `v` when not finite or 0); [`Error::NoValue`] when the result is not
/// finite.
///
/// # Examples
///
/// ```
/// let k = ricemath_fluid_fittings::basis::k_from_pressure_drop(1000.0_f64, 1000.0, 2.0);
/// assert_eq!(k, Ok(0.5));
/// ```
pub fn k_from_pressure_drop<T: Float>(dp: T, rho: T, v: T) -> Result<T, Error> {
    check_non_negative("dp", dp)?;
    check_positive("rho", rho)?;
    check_finite("v", v)?;
    if v.abs() <= T::ZERO {
        return Err(Error::InvalidInput {
            name: "v",
            reason: "must not be 0",
        });
    }
    value(dp * T::TWO / (rho * (v * v)))
}
