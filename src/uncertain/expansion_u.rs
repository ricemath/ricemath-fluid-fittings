//! Uncertain forms of the functions of `expansion`.

use crate::expansion::expansion_sudden;
use crate::float::Float;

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
