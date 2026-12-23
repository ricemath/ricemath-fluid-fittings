//! Uncertain forms of the functions of `basis`.

use crate::basis::{change_k_basis, k_from_pressure_drop, pressure_drop};
use crate::float::Float;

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
