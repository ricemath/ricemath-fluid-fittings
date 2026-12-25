//! Uncertain forms of the functions of `valve`.

use crate::float::Float;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, above, finish, split};
use crate::valve::{cv_to_k, cv_to_kv, k_to_cv, k_to_kv, kv_area, kv_per_cv, kv_to_cv, kv_to_k};

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`cv_to_kv`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::cv_to_kv_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = cv_to_kv_u(m(100.0_f64, 1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn cv_to_kv_u<T: Float>(cv: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[cv]);
    cv_to_kv_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`cv_to_kv`] with the full gradient `[cv]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::cv_to_kv_propagate;
/// let p = cv_to_kv_propagate([100.0_f64], [0.0_f64; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn cv_to_kv_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [cv] = values;
    finish(
        cv_to_kv(cv),
        &values,
        &std_devs,
        corr,
        &[above("cv", 0.0)],
        |x| {
            let [cv] = *x;
            let _ = cv;
            [kv_per_cv::<f64>()]
        },
    )
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`kv_to_cv`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::kv_to_cv_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = kv_to_cv_u(m(100.0_f64, 1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn kv_to_cv_u<T: Float>(kv: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[kv]);
    kv_to_cv_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`kv_to_cv`] with the full gradient `[kv]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::kv_to_cv_propagate;
/// let p = kv_to_cv_propagate([100.0_f64], [0.0_f64; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn kv_to_cv_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    corr: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [kv] = values;
    finish(
        kv_to_cv(kv),
        &values,
        &std_devs,
        corr,
        &[above("kv", 0.0)],
        |x| {
            let [kv] = *x;
            let _ = kv;
            [1.0 / kv_per_cv::<f64>()]
        },
    )
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`k_to_kv`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::k_to_kv_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = k_to_kv_u(m(5.0_f64, 0.1), m(0.05, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn k_to_kv_u<T: Float>(k: Measured<T>, d: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[k, d]);
    k_to_kv_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`k_to_kv`] with the full gradient `[k, d]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::k_to_kv_propagate;
/// let p = k_to_kv_propagate([5.0_f64, 0.05], [0.0_f64; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn k_to_kv_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [k, d] = values;
    finish(
        k_to_kv(k, d),
        &values,
        &std_devs,
        corr,
        &[above("k", 0.0), above("d", 0.0)],
        |x| {
            let [k, d] = *x;
            let kv = kv_area::<f64>() * d * d * libm::sqrt(200.0 / k);
            [-kv / (2.0 * k), 2.0 * kv / d]
        },
    )
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`kv_to_k`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::kv_to_k_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = kv_to_k_u(m(50.0_f64, 1.0), m(0.05, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn kv_to_k_u<T: Float>(
    kv: Measured<T>,
    d: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[kv, d]);
    kv_to_k_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: No free primary source was found for the definition of Kv (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`kv_to_k`] with the full gradient `[kv, d]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::kv_to_k_propagate;
/// let p = kv_to_k_propagate([50.0_f64, 0.05], [0.0_f64; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn kv_to_k_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [kv, d] = values;
    finish(
        kv_to_k(kv, d),
        &values,
        &std_devs,
        corr,
        &[above("kv", 0.0), above("d", 0.0)],
        |x| {
            let [kv, d] = *x;
            let q = kv_area::<f64>() * d * d / kv;
            let k = 200.0 * q * q;
            [-2.0 * k / kv, 4.0 * k / d]
        },
    )
}

/// # Usage
///
/// [`k_to_cv`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::k_to_cv_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = k_to_cv_u(m(5.0_f64, 0.1), m(0.05, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn k_to_cv_u<T: Float>(k: Measured<T>, d: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[k, d]);
    k_to_cv_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`k_to_cv`] with the full gradient `[k, d]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::k_to_cv_propagate;
/// let p = k_to_cv_propagate([5.0_f64, 0.05], [0.0_f64; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn k_to_cv_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [k, d] = values;
    finish(
        k_to_cv(k, d),
        &values,
        &std_devs,
        corr,
        &[above("k", 0.0), above("d", 0.0)],
        |x| {
            let [k, d] = *x;
            let c = kv_per_cv::<f64>();
            let kv = kv_area::<f64>() * d * d * libm::sqrt(200.0 / k);
            [-kv / (2.0 * k) / c, 2.0 * kv / d / c]
        },
    )
}

/// # Usage
///
/// [`cv_to_k`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::cv_to_k_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = cv_to_k_u(m(50.0_f64, 1.0), m(0.05, 0.001)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn cv_to_k_u<T: Float>(
    cv: Measured<T>,
    d: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[cv, d]);
    cv_to_k_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`cv_to_k`] with the full gradient `[cv, d]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::valve::cv_to_k_propagate;
/// let p = cv_to_k_propagate([50.0_f64, 0.05], [0.0_f64; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn cv_to_k_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [cv, d] = values;
    finish(
        cv_to_k(cv, d),
        &values,
        &std_devs,
        corr,
        &[above("cv", 0.0), above("d", 0.0)],
        |x| {
            let [cv, d] = *x;
            let q = kv_area::<f64>() * d * d / (cv * kv_per_cv::<f64>());
            let k = 200.0 * q * q;
            [-2.0 * k / cv, 4.0 * k / d]
        },
    )
}
