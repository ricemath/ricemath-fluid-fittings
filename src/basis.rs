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

/// Moves a loss coefficient `K` from one pipe diameter to another. Use it when `K` is given for one
/// pipe and you work with the other pipe.
///
/// The loss coefficient referred to the diameter `d2`, of a coefficient `k1` referred to the
/// diameter `d1`: `K2 = K1 (d2 / d1)^4`.
///
/// Order of operations: `r = d2 / d1`, `s = r * r`, `k1 * (s * s)`.
///
/// # Usage
///
/// Use when the same flow and pressure loss need a different reference diameter;
/// use [`crate::pressure_drop`] when you need the loss in Pa.
/// `k1` is dimensionless, finite and nonnegative; `d1` and `d2` are finite,
/// positive diameters in one common length unit. Either diameter may be larger.
/// Do not mix length units or reverse the old (`d1`) and new (`d2`) bases.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k1` when not finite or below 0; `d1`, `d2` when not finite or
/// not greater than 0); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::change_k_basis;
/// let k2 = change_k_basis(1.0_f64, 0.1, 0.2).unwrap();
/// assert_eq!(k2, 16.0);
/// ```
///
/// # How it fits
///
/// Call it after a function that gives K for one pipe, and before
/// [`pressure_drop`] when you want the speed of the other pipe. For example,
/// [`expansion_sudden`](crate::expansion_sudden) refers K to the small pipe, and this function
/// refers it to the large pipe. Method: see [continuity
/// equation](https://en.wikipedia.org/wiki/Continuity_equation).
///
/// # See also
///
/// - [`pressure_drop`]: convert K to pressure loss.
/// - [`k_from_pressure_drop`]: recover K from a measured loss.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definition of the loss coefficient (dp = K rho v^2 / 2) and the continuity equation; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/basis.yaml` for validation routes and domain versus recalled validity ranges.
pub fn change_k_basis<T: Float>(k1: T, d1: T, d2: T) -> Result<T, Error> {
    check_non_negative("k1", k1)?;
    check_positive("d1", d1)?;
    check_positive("d2", d2)?;
    let r = d2 / d1;
    let s = r * r;
    value(k1 * (s * s))
}

/// Tells you how much pressure a fitting takes from the flow, in pascals. Use it when you know `K`,
/// the fluid density and the speed.
///
/// The pressure drop (Pa) of a loss coefficient `k` at the density `rho` (kg/m^3) and the
/// velocity `v` (m/s): `dp = K rho v^2 / 2`.
///
/// Order of operations: `((k * rho) * (v * v)) * 0.5`.
///
/// # Usage
///
/// Use to turn a dimensionless loss coefficient into pressure loss in Pa;
/// use [`k_from_pressure_drop`] for the inverse.
/// `k` is finite and nonnegative, `rho` is finite and positive (kg/m^3), and
/// `v` is finite (m/s). Zero or negative velocity is allowed: velocity is squared.
/// Use velocity at the coefficient's reference diameter, not another cross-section;
/// do not supply density in g/cm^3.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`k` when not finite or below 0, `rho` when not finite or not
/// greater than 0, `v` when not finite); [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::pressure_drop;
/// let dp = pressure_drop(0.5_f64, 1000.0, 2.0).unwrap();
/// assert_eq!(dp, 1000.0);
/// ```
///
/// # How it fits
///
/// Get K from a fitting function, for example [`bend_rounded`](crate::bend_rounded),
/// [`entrance_sharp`](crate::entrance_sharp) or
/// [`orifice_loss_coefficient`](crate::orifice_loss_coefficient). Use
/// [`k_from_pressure_drop`] for the reverse, and
/// [`change_k_basis`] if K refers to another pipe. Method: see [dynamic
/// pressure](https://en.wikipedia.org/wiki/Dynamic_pressure).
///
/// # See also
///
/// - [`k_from_pressure_drop`]: inverse conversion.
/// - [`change_k_basis`]: change the reference diameter.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definition of the loss coefficient (dp = K rho v^2 / 2) and the continuity equation; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/basis.yaml` for validation routes and domain versus recalled validity ranges.
pub fn pressure_drop<T: Float>(k: T, rho: T, v: T) -> Result<T, Error> {
    check_non_negative("k", k)?;
    check_positive("rho", rho)?;
    check_finite("v", v)?;
    value(k * rho * (v * v) * T::HALF)
}

/// Tells you the loss coefficient `K` of a fitting from a pressure drop that you measured. Use it
/// to turn a test result into a `K` value.
///
/// The loss coefficient of a pressure drop `dp` (Pa) at the density `rho` (kg/m^3) and the
/// velocity `v` (m/s): `K = 2 dp / (rho v^2)`.
///
/// Order of operations: `(dp * 2) / (rho * (v * v))`.
///
/// # Usage
///
/// Use to infer dimensionless K from a measured pressure loss;
/// use [`pressure_drop`] to predict the loss from K.
/// `dp` is finite and nonnegative (Pa), `rho` is finite and positive (kg/m^3),
/// and `v` is finite and nonzero (m/s); either velocity sign is allowed.
/// Use the velocity at the desired reference diameter. Zero velocity is invalid
/// even when `dp` is zero; do not substitute pressure in bar for Pa.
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
/// use ricemath_fluid_fittings::k_from_pressure_drop;
/// let k = k_from_pressure_drop(1000.0_f64, 1000.0, 2.0).unwrap();
/// assert_eq!(k, 0.5);
/// ```
///
/// # How it fits
///
/// Use the K with [`change_k_basis`] to refer it to another pipe, or with
/// [`k_to_kv`](crate::k_to_kv) to state it as a valve rating. Method: see [dynamic
/// pressure](https://en.wikipedia.org/wiki/Dynamic_pressure).
///
/// # See also
///
/// - [`pressure_drop`]: inverse conversion.
/// - [`change_k_basis`]: refer K to another diameter.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The definition of the loss coefficient (dp = K rho v^2 / 2) and the continuity equation; fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/basis.yaml` for validation routes and domain versus recalled validity ranges.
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

use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, above, finish, free, split,
};

/// # Usage
///
/// [`change_k_basis`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::basis::change_k_basis_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = change_k_basis_u(m(0.5_f64, 0.01), m(0.1, 0.001), m(0.05, 0.001)).unwrap();
/// assert_eq!(r.value, 0.5 * 0.0625);
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn change_k_basis_u<T: Float>(
    k1: Measured<T>,
    d1: Measured<T>,
    d2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[k1, d1, d2]);
    change_k_basis_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`change_k_basis`] with the full gradient `[dk1, dd1, dd2]` and an optional correlation matrix.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::basis::change_k_basis_propagate;
/// let p = change_k_basis_propagate([0.5_f64, 0.1, 0.05], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn change_k_basis_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [k1, d1, d2] = values;
    finish(
        change_k_basis(k1, d1, d2),
        &values,
        &std_devs,
        corr,
        &[above("k1", 0.0), above("d1", 0.0), above("d2", 0.0)],
        |x| {
            let [k, a, b] = *x;
            let r4 = (b / a) * (b / a) * (b / a) * (b / a);
            [r4, -4.0 * k * r4 / a, 4.0 * k * r4 / b]
        },
    )
}

/// # Usage
///
/// [`pressure_drop`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::basis::pressure_drop_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = pressure_drop_u(m(1.0_f64, 0.0), m(1000.0, 0.0), m(2.0, 0.0)).unwrap();
/// assert_eq!((r.value, r.std_dev), (2000.0, 0.0));
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn pressure_drop_u<T: Float>(
    k: Measured<T>,
    rho: Measured<T>,
    v: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split(&[k, rho, v]);
    pressure_drop_propagate(x, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`pressure_drop`] with the full gradient `[dk, drho, dv]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::basis::pressure_drop_propagate;
/// let p = pressure_drop_propagate([1.0_f64, 1000.0, 2.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn pressure_drop_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [k, rho, v] = values;
    finish(
        pressure_drop(k, rho, v),
        &values,
        &std_devs,
        corr,
        &[above("k", 0.0), above("rho", 0.0), free("v")],
        |x| {
            let [k, rho, v] = *x;
            [rho * v * v * 0.5, k * v * v * 0.5, k * rho * v]
        },
    )
}

/// # Usage
///
/// [`k_from_pressure_drop`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::basis::k_from_pressure_drop_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = k_from_pressure_drop_u(m(2000.0_f64, 10.0), m(1000.0, 1.0), m(2.0, 0.01)).unwrap();
/// assert_eq!(r.value, 1.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn k_from_pressure_drop_u<T: Float>(
    dp: Measured<T>,
    rho: Measured<T>,
    v: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (x, s) = split(&[dp, rho, v]);
    k_from_pressure_drop_propagate(x, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`k_from_pressure_drop`] with the full gradient `[ddp, drho, dv]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::basis::k_from_pressure_drop_propagate;
/// let p = k_from_pressure_drop_propagate([2000.0_f64, 1000.0, 2.0], [0.0; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn k_from_pressure_drop_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [dp, rho, v] = values;
    finish(
        k_from_pressure_drop(dp, rho, v),
        &values,
        &std_devs,
        corr,
        &[above("dp", 0.0), above("rho", 0.0), free("v")],
        |x| {
            let [dp, rho, v] = *x;
            let q = rho * v * v;
            [
                2.0 / q,
                -2.0 * dp / (rho * q),
                -4.0 * dp / (rho * v * v * v),
            ]
        },
    )
}
