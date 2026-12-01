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

/// The loss coefficient of a sudden expansion from the diameter `d1` to the diameter `d2`,
/// referred to the velocity in `d1`: `K1 = (1 - (d1/d2)^2)^2` (Borda-Carnot).
///
/// Diameters in any one length unit. `d1 = d2` gives exactly 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`d1`, then `d2`) when a diameter is not finite or not greater
/// than 0, and (`d1`) when `d1 > d2`; [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::expansion::expansion_sudden;
/// assert_eq!(expansion_sudden(0.5_f64, 1.0), Ok(0.5625));
/// assert_eq!(expansion_sudden(0.3_f32, 0.3), Ok(0.0));
/// ```
pub fn expansion_sudden<T: Float>(d1: T, d2: T) -> Result<T, Error> {
    let r = ratio("d1", d1, "d2", d2)?;
    let om2 = r.one_minus_pow(2);
    value(om2 * om2)
}
