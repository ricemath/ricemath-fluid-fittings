//! The sudden (sharp-edged) expansion: the Borda-Carnot loss.
//!
//! Status: implemented (seed). Spec: `spec/expansion.yaml`. Design point G5 of `PLAN.md`.
//!
//! The momentum balance over a sudden expansion from the diameter `d1` to `d2 >= d1` gives
//! the loss coefficient, referred to the velocity in `d1`:
//!
//! ```text
//! K1 = (1 - beta^2)^2,   beta = d1 / d2
//! ```
//!
//! Method: `1 - beta^2` is `(1 - beta)(1 + beta)` with `1 - beta = (d2 - d1) / d2`
//! (`crate::error::ratio`), so a ratio near 1 keeps its relative accuracy. A form that
//! computes `1 - beta * beta` fails the fixture rows near `beta = 1`.

use crate::error::{Error, ratio, value};
use crate::float::Float;

/// Tells you the loss when a pipe gets wider in one step. Use it when a small pipe ends in a large
/// pipe or a tank.
///
/// The loss coefficient of a sudden expansion from the diameter `d1` to the diameter `d2`,
/// referred to the velocity in `d1`: `K1 = (1 - (d1/d2)^2)^2` (Borda-Carnot).
///
/// Diameters in any one length unit. `d1 = d2` gives exactly 0.
///
/// # Usage
///
/// Use for an abrupt expansion; use [`crate::diffuser_conical`] for a gradual cone.
/// `d1` and `d2` are finite, positive diameters in one length unit with `d1 <= d2`.
/// Dimensionless K uses upstream velocity in `d1`; equal diameters give zero.
/// Do not reverse the diameters or use downstream velocity without changing basis.
/// PLAN.md recalls turbulent flow with a uniform velocity profile; these validity
/// conditions are not checked.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d1`, then `d2`) when a diameter is not finite or not greater
/// than 0, and (`d1`) when `d1 > d2`; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::expansion_sudden;
/// assert_eq!(expansion_sudden(0.05_f64, 0.1), Ok(0.5625));
/// ```
///
/// # How it fits
///
/// For a gradual widening, use [`diffuser_conical`](crate::diffuser_conical),
/// [`diffuser_curved`](crate::diffuser_curved) or
/// [`diffuser_pipe_reducer`](crate::diffuser_pipe_reducer). For the matching narrowing, use
/// [`contraction_sudden`](crate::contraction_sudden). To refer K to the large pipe, use
/// [`change_k_basis`](crate::change_k_basis). Method: see [Borda-Carnot
/// equation](https://en.wikipedia.org/wiki/Borda%E2%80%93Carnot_equation).
///
/// # See also
///
/// - [`diffuser_conical`](crate::diffuser_conical): gradual expansion.
/// - [`contraction_sudden`](crate::contraction_sudden): abrupt contraction.
/// - [`change_k_basis`](crate::change_k_basis): refer K to downstream velocity.
///
/// Precision: computes in the caller's `Float` type (`f32` arithmetic for `f32`, `f64` for `f64`); coefficients use `T::from_f64`, transcendental math uses type-specific `libm`.
/// Sources: The Borda-Carnot loss from the momentum balance of a sudden expansion (textbook mechanics); fluids (Caleb Bell), version 1.3.1, MIT. All locator: missing; read: none. See `spec/expansion.yaml` for validation routes and domain versus recalled validity ranges.
pub fn expansion_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error> {
    let r = ratio("d1", d1, "d2", d2)?;
    let om2 = r.one_minus_pow(2);
    value(om2 * om2)
}

use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, above, finish, split};

/// # Usage
///
/// [`expansion_sudden`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::expansion::expansion_sudden_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = expansion_sudden_u(m(0.5_f64, 0.001), m(1.0, 0.001)).unwrap();
/// assert_eq!(r.value, 0.5625);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn expansion_sudden_u<T: Float>(
    d1: Measured<T>,
    d2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d1, d2]);
    expansion_sudden_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`expansion_sudden`] with the full gradient `[dd1, dd2]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::expansion::expansion_sudden_propagate;
/// let p = expansion_sudden_propagate([0.5_f64, 1.0], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn expansion_sudden_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [d1, d2] = values;
    let mut limits = [above("d1", 0.0), above("d2", 0.0)];
    // d1 <= d2 is a limit of d1 at the nominal d2.
    limits[0].hi = Some(d2.to_f64());
    finish(
        expansion_sudden(d1, d2),
        &values,
        &std_devs,
        corr,
        &limits,
        |x| {
            let [a, b] = *x;
            let om = 1.0 - a * a / (b * b);
            [-4.0 * om * a / (b * b), 4.0 * om * a * a / (b * b * b)]
        },
    )
}
