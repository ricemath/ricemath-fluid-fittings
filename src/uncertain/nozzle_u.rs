//! Uncertain forms of the functions of `nozzle`.
//!
//! Every nozzle function needs `0 < d_o < d`. The ratio `beta = d_o / d` has the slopes
//! `1 / d` for `d_o` and `-beta / d` for `d`.

use crate::float::Float;
use crate::nozzle::{
    isa_1932_nozzle_coefficient, long_radius_nozzle_coefficient, nozzle_expansibility,
    venturi_nozzle_coefficient,
};
use crate::uncertain::{
    Limit, Measured, Propagated, Uncertain, UncertainError, above, finish, split,
};

/// The limit of the throat diameter: more than 0 and less than the pipe diameter.
fn throat_limit(d: f64) -> Limit {
    let mut l = above("d_o", 0.0);
    l.hi = Some(d);
    l
}

/// The limit of the pipe diameter: more than the throat diameter.
fn pipe_limit(d_o: f64) -> Limit {
    above("d", d_o)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The only free source of the fitted numbers takes them from a paid standard (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`isa_1932_nozzle_coefficient`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::isa_1932_nozzle_coefficient_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = isa_1932_nozzle_coefficient_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(1.0e5, 1.0e3)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn isa_1932_nozzle_coefficient_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    re_d: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, re_d]);
    isa_1932_nozzle_coefficient_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The only free source of the fitted numbers takes them from a paid standard (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`isa_1932_nozzle_coefficient`] with the full gradient `[d, d_o, re_d]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::isa_1932_nozzle_coefficient_propagate;
/// let p = isa_1932_nozzle_coefficient_propagate([0.1_f64, 0.05, 1.0e5], [0.0_f64; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn isa_1932_nozzle_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, d_o, re_d] = values;
    finish(
        isa_1932_nozzle_coefficient(d, d_o, re_d),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            throat_limit(d.to_f64()),
            above("re_d", 0.0),
        ],
        |x| {
            let [d, d_o, re_d] = *x;
            let b = d_o / d;
            let q = libm::pow(1.0e6 / re_d, 1.15);
            let slope = 0.00175 * b * b - 0.0033 * libm::pow(b, 4.15);
            let db = -0.2262 * 4.1 * libm::pow(b, 3.1)
                - (0.0035 * b - 0.0033 * 4.15 * libm::pow(b, 3.15)) * q;
            [-db * b / d, db / d, slope * 1.15 * q / re_d]
        },
    )
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The only free source of the fitted numbers takes them from a paid standard (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`long_radius_nozzle_coefficient`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::long_radius_nozzle_coefficient_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = long_radius_nozzle_coefficient_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(1.0e5, 1.0e3)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn long_radius_nozzle_coefficient_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    re_d: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, re_d]);
    long_radius_nozzle_coefficient_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The only free source of the fitted numbers takes them from a paid standard (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`long_radius_nozzle_coefficient`] with the full gradient `[d, d_o, re_d]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::long_radius_nozzle_coefficient_propagate;
/// let p = long_radius_nozzle_coefficient_propagate([0.1_f64, 0.05, 1.0e5], [0.0_f64; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn long_radius_nozzle_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, d_o, re_d] = values;
    finish(
        long_radius_nozzle_coefficient(d, d_o, re_d),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            throat_limit(d.to_f64()),
            above("re_d", 0.0),
        ],
        |x| {
            let [d, d_o, re_d] = *x;
            let b = d_o / d;
            let r = libm::sqrt(b * 1.0e6 / re_d);
            let db = -0.00653 * r / (2.0 * b);
            [-db * b / d, db / d, 0.00653 * r / (2.0 * re_d)]
        },
    )
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The only free source of the fitted numbers takes them from a paid standard (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`venturi_nozzle_coefficient`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::venturi_nozzle_coefficient_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = venturi_nozzle_coefficient_u(m(0.1_f64, 0.0005), m(0.05, 0.0005)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn venturi_nozzle_coefficient_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o]);
    venturi_nozzle_coefficient_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The only free source of the fitted numbers takes them from a paid standard (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`venturi_nozzle_coefficient`] with the full gradient `[d, d_o]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::venturi_nozzle_coefficient_propagate;
/// let p = venturi_nozzle_coefficient_propagate([0.1_f64, 0.05], [0.0_f64; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn venturi_nozzle_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [d, d_o] = values;
    finish(
        venturi_nozzle_coefficient(d, d_o),
        &values,
        &std_devs,
        corr,
        &[pipe_limit(d_o.to_f64()), throat_limit(d.to_f64())],
        |x| {
            let [d, d_o] = *x;
            let b = d_o / d;
            let db = -0.196 * 4.5 * libm::pow(b, 3.5);
            [-db * b / d, db / d]
        },
    )
}

/// # Usage
///
/// [`nozzle_expansibility`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::nozzle_expansibility_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = nozzle_expansibility_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(2.0e5, 1.0e3), m(1.5e5, 1.0e3), m(1.4, 0.01)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn nozzle_expansibility_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    p1: Measured<T>,
    p2: Measured<T>,
    kappa: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, p1, p2, kappa]);
    nozzle_expansibility_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`nozzle_expansibility`] with the full gradient `[d, d_o, p1, p2, kappa]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::nozzle::nozzle_expansibility_propagate;
/// let p = nozzle_expansibility_propagate([0.1_f64, 0.05, 2.0e5, 1.5e5, 1.4], [0.0_f64; 5], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn nozzle_expansibility_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    corr: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [d, d_o, p1, p2, kappa] = values;
    finish(
        nozzle_expansibility(d, d_o, p1, p2, kappa),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            throat_limit(d.to_f64()),
            p1_limit(p2.to_f64()),
            p2_limit(p1.to_f64()),
            above("kappa", 1.0),
        ],
        |x| {
            let [d, d_o, p1, p2, kappa] = *x;
            let eps = nozzle_expansibility(d, d_o, p1, p2, kappa).unwrap_or(1.0);
            let (de, dp1, dp2, dk) = expansibility_slopes(eps, d_o / d, p1, p2, kappa);
            [-de * (d_o / d) / d, de / d, dp1, dp2, dk]
        },
    )
}

/// The limit of `p1`: not less than `p2`.
fn p1_limit(p2: f64) -> Limit {
    above("p1", p2.max(0.0))
}

/// The limit of `p2`: more than 0 and not more than `p1`.
fn p2_limit(p1: f64) -> Limit {
    let mut l = above("p2", 0.0);
    l.hi = Some(p1);
    l
}

/// The slopes of the expansibility `eps` for beta, `p1`, `p2` and `kappa`.
///
/// `eps^2 = kappa g / (kappa - 1) * (1 - beta^4) / (1 - beta^4 g) * w / u`, with
/// `u = (p1 - p2) / p1`, `t = ln(1 - u)`, `g = exp(2 t / kappa)` and
/// `w = 1 - exp(t (kappa - 1) / kappa)`. At `u = 0` the removable limit is used.
fn expansibility_slopes(eps: f64, b: f64, p1: f64, p2: f64, k: f64) -> (f64, f64, f64, f64) {
    let u = (p1 - p2) / p1;
    let b4 = b * b * b * b;
    let om4 = 1.0 - b4;
    let s_beta = if u < 1e-7 {
        0.0
    } else {
        let t = libm::log1p(-u);
        let g = libm::exp(2.0 * t / k);
        -4.0 * b * b * b / om4 + 4.0 * b * b * b * g / (1.0 - b4 * g)
    };
    let (s_u, s_kappa) = if u < 1e-7 {
        let c = -1.5 / k - 2.0 * b4 / (k * om4);
        (c, 0.0)
    } else {
        let t = libm::log1p(-u);
        let g = libm::exp(2.0 * t / k);
        let den = 1.0 - b4 * g;
        let h = libm::exp(t * (k - 1.0) / k);
        let w = -libm::expm1(t * (k - 1.0) / k);
        let dt = 2.0 / k + 2.0 * b4 * g / (k * den) - h * (k - 1.0) / (k * w);
        let du = -dt / (1.0 - u) - 1.0 / u;
        let dk = 1.0 / k
            - 1.0 / (k - 1.0)
            - 2.0 * t / (k * k)
            - b4 * g * 2.0 * t / (k * k) / den
            - h * t / (k * k * w);
        (du, dk)
    };
    let half = eps / 2.0;
    (
        half * s_beta,
        half * s_u * p2 / (p1 * p1),
        -half * s_u / p1,
        half * s_kappa,
    )
}
