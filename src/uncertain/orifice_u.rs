//! Uncertain forms of the functions of `orifice`.
//!
//! The slopes use `beta = d_o / d`, which has the slopes `1 / d` for `d_o` and `-beta / d`
//! for `d`. The Reader-Harris/Gallagher coefficient has one seam, at `d = 0.07112 m`: the
//! last term is added below it. Its step is 0 there (`2.8 * 0.0254 = 0.07112`), so the
//! seam is a corner. Near it the gradient of the side with the larger `std_dev` is used.

use crate::float::Float;
use crate::meter::Taps;
use crate::orifice::{
    orifice_coefficient, orifice_coefficient_from_loss, orifice_expansibility,
    orifice_loss_coefficient, orifice_pressure_loss, orifice_quarter_circle_coefficient,
};
use crate::uncertain::{
    Limit, Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind, above, finish,
    split,
};

/// The pipe diameter below which the small-pipe term is added (m).
pub(crate) const SEAM_D: f64 = 0.07112;

/// The limit of the orifice diameter: more than 0 and at most the pipe diameter.
fn plate_limit(d: f64) -> Limit {
    let mut l = above("d_o", 0.0);
    l.hi = Some(d);
    l
}

/// The limit of the pipe diameter: not less than the orifice diameter.
fn pipe_limit(d_o: f64) -> Limit {
    above("d", d_o)
}

/// The variance of a gradient `g` for the `std_dev`s `u` and the correlation `corr`.
fn variance<const N: usize>(g: &[f64; N], u: &[f64; N], corr: Option<&[[f64; N]; N]>) -> f64 {
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            let r = match corr {
                Some(m) => m.get(i).and_then(|c| c.get(j)).copied().unwrap_or(0.0),
                None => f64::from(u8::from(i == j)),
            };
            let gi = g.get(i).copied().unwrap_or(0.0);
            let gj = g.get(j).copied().unwrap_or(0.0);
            let ui = u.get(i).copied().unwrap_or(0.0);
            let uj = u.get(j).copied().unwrap_or(0.0);
            var += gi * gj * ui * uj * r;
        }
    }
    var
}

/// The gradient to use at the seam `d = 0.07112`, and whether the nominal point is near it.
///
/// `d` is the nominal pipe diameter, `sd` its `std_dev`. Within 2 `sd` of the seam the gradient
/// of the side with the larger variance is used (the step is 0, so `std_dev = u`). Never
/// mixes the slopes of two sides.
pub(crate) fn seam_gradient<const N: usize>(
    d: f64,
    sd: f64,
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
    grad: impl Fn(bool) -> [f64; N],
) -> ([f64; N], bool) {
    if sd > 0.0 && (d - SEAM_D).abs() <= 2.0 * sd {
        let small = grad(true);
        let large = grad(false);
        if variance(&small, u, corr) >= variance(&large, u, corr) {
            (small, true)
        } else {
            (large, true)
        }
    } else {
        (grad(d < SEAM_D), false)
    }
}

/// Adds the `near_limit` warning for the pipe diameter when none is set.
pub(crate) fn mark_seam<T, const N: usize>(p: &mut Propagated<T, N>, near: bool) {
    if near && p.output.warning.is_none() {
        p.output.warning = Some(Warning {
            kind: WarningKind::NearLimit,
            input: "d",
        });
    }
}

/// The slopes `[d, d_o, re_d]` of the Reader-Harris/Gallagher coefficient on one side.
///
/// `small` tells that the small-pipe term is added.
pub(crate) fn coefficient_slopes(d: f64, d_o: f64, re: f64, taps: Taps, small: bool) -> [f64; 3] {
    let b = d_o / d;
    let (l1, l2) = match taps {
        Taps::Corner => (0.0, 0.0),
        Taps::DAndHalfD => (1.0, 0.47),
        Taps::Flange => (0.0254 / d, 0.0254 / d),
    };
    // dL/dd for flange taps is -L/d.
    let (dl1, dl2) = match taps {
        Taps::Flange => (-l1 / d, -l2 / d),
        Taps::Corner | Taps::DAndHalfD => (0.0, 0.0),
    };
    let a = libm::pow(19_000.0 * b / re, 0.8);
    let a_b = 0.8 * a / b;
    let a_re = -0.8 * a / re;
    // Terms 1 and 2.
    let mut c_b = 0.0522 * b - 1.728 * libm::pow(b, 7.0);
    let t2 = 0.000_521 * libm::pow(1.0e6 * b / re, 0.7);
    c_b += 0.7 * t2 / b;
    let mut c_re = -0.7 * t2 / re;
    // Term 3.
    let bb = 0.0188 + 0.0063 * a;
    let pw = libm::pow(b, 3.5);
    let qq = libm::pow(1.0e6 / re, 0.3);
    c_b += 0.0063 * a_b * pw * qq + bb * 3.5 * pw / b * qq;
    c_re += 0.0063 * a_re * pw * qq - bb * pw * 0.3 * qq / re;
    // Term 4.
    let tap = 0.043 + 0.08 * libm::exp(-10.0 * l1) - 0.123 * libm::exp(-7.0 * l1);
    let tap_l = -0.8 * libm::exp(-10.0 * l1) + 0.861 * libm::exp(-7.0 * l1);
    let f = 1.0 - 0.11 * a;
    let b4 = libm::pow(b, 4.0);
    let om4 = 1.0 - b4;
    let g = b4 / om4;
    let g_b = 4.0 * libm::pow(b, 3.0) / (om4 * om4);
    c_b += tap * (-0.11 * a_b) * g + tap * f * g_b;
    c_re += tap * (-0.11 * a_re) * g;
    let c_l1 = tap_l * f * g;
    // Term 5.
    let m2 = 2.0 * l2 / (1.0 - b);
    let e = m2 - 0.8 * libm::pow(m2, 1.1);
    let e_m = 1.0 - 0.88 * libm::pow(m2, 0.1);
    let m2_b = 2.0 * l2 / ((1.0 - b) * (1.0 - b));
    let m2_l = 2.0 / (1.0 - b);
    c_b += -0.031 * (e_m * m2_b * libm::pow(b, 1.3) + e * 1.3 * libm::pow(b, 0.3));
    let c_l2 = -0.031 * e_m * m2_l * libm::pow(b, 1.3);
    // Term 6, below the seam.
    let mut c_d_explicit = 0.0;
    if small {
        c_b += -0.011 * (2.8 - d / 0.0254);
        c_d_explicit = -0.011 * (0.75 - b) / 0.0254;
    }
    [
        -c_b * b / d + c_d_explicit + c_l1 * dl1 + c_l2 * dl2,
        c_b / d,
        c_re,
    ]
}

/// # Usage
///
/// [`orifice_coefficient`] with an uncertainty for each real input. The taps stay plain.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::meter::Taps;
/// use ricemath_fluid_fittings::orifice::orifice_coefficient_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = orifice_coefficient_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(1.0e5, 1.0e3), Taps::Corner).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn orifice_coefficient_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    re_d: Measured<T>,
    taps: Taps,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, re_d]);
    orifice_coefficient_propagate(v, s, taps, None).map(|p| p.output)
}

/// # Usage
///
/// [`orifice_coefficient`] with the full gradient `[d, d_o, re_d]`. Within 2 `std_dev` of
/// `d = 0.07112` the result has the `near_limit` warning for `d`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::meter::Taps;
/// use ricemath_fluid_fittings::orifice::orifice_coefficient_propagate;
/// let p = orifice_coefficient_propagate([0.1_f64, 0.05, 1.0e5], [0.0_f64; 3], Taps::Corner, None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn orifice_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    taps: Taps,
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, d_o, re_d] = values;
    let [sd, _, _] = std_devs;
    let mut u = [0.0_f64; 3];
    for (dst, v) in u.iter_mut().zip(&std_devs) {
        *dst = v.to_f64();
    }
    let mut near = false;
    let mut result = finish(
        orifice_coefficient(d, d_o, re_d, taps),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            plate_limit(d.to_f64()),
            above("re_d", 0.0),
        ],
        |x| {
            let [d, d_o, re] = *x;
            let (g, n) = seam_gradient(d, sd.to_f64(), &u, corr, |small| {
                coefficient_slopes(d, d_o, re, taps, small)
            });
            near = n;
            g
        },
    )?;
    mark_seam(&mut result, near);
    Ok(result)
}

/// The slope of the polynomial `0.351 + 0.256 b^4 + 0.93 b^8` for beta.
fn expansibility_poly_slope(b: f64) -> f64 {
    1.024 * b * b * b + 7.44 * libm::pow(b, 7.0)
}

/// # Usage
///
/// [`orifice_expansibility`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_expansibility_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = orifice_expansibility_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(2.0e5, 1.0e3), m(1.8e5, 1.0e3), m(1.4, 0.01)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn orifice_expansibility_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    p1: Measured<T>,
    p2: Measured<T>,
    kappa: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, p1, p2, kappa]);
    orifice_expansibility_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`orifice_expansibility`] with the full gradient `[d, d_o, p1, p2, kappa]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_expansibility_propagate;
/// let p = orifice_expansibility_propagate([0.1_f64, 0.05, 2.0e5, 1.8e5, 1.4], [0.0_f64; 5], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn orifice_expansibility_propagate<T: Float>(
    values: [T; 5],
    std_devs: [T; 5],
    corr: Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [d, d_o, p1, p2, kappa] = values;
    let mut p2_limit = above("p2", 0.0);
    p2_limit.hi = Some(p1.to_f64());
    finish(
        orifice_expansibility(d, d_o, p1, p2, kappa),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            plate_limit(d.to_f64()),
            above("p1", p2.to_f64().max(0.0)),
            p2_limit,
            above("kappa", 0.0),
        ],
        |x| {
            let [d, d_o, p1, p2, k] = *x;
            let b = d_o / d;
            let b4 = libm::pow(b, 4.0);
            let poly = 0.351 + 0.256 * b4 + 0.93 * b4 * b4;
            let l = libm::log(p2 / p1);
            let e = libm::exp(l / k);
            let w = 1.0 - e;
            let db = -expansibility_poly_slope(b) * w;
            [
                -db * b / d,
                db / d,
                -poly * e / (k * p1),
                poly * e / (k * p2),
                -poly * e * l / (k * k),
            ]
        },
    )
}

/// The terms of the loss formulas: `(om4, q, cb, [om4_b, q_b, cb_b], [q_c, cb_c])`.
///
/// `om4 = 1 - b^4`, `cb = c b^2`, `q = sqrt(om4 + cb^2)`; the slopes are for beta and `c`.
fn loss_terms(b: f64, c: f64) -> (f64, f64, f64, [f64; 3], [f64; 2]) {
    let b2 = b * b;
    let b3 = b2 * b;
    let om4 = 1.0 - b2 * b2;
    let cb = c * b2;
    let q = libm::sqrt(om4 + cb * cb);
    let q_b = (-4.0 * b3 + 4.0 * c * c * b3) / (2.0 * q);
    let q_c = cb * b2 / q;
    (om4, q, cb, [-4.0 * b3, q_b, 2.0 * c * b], [q_c, b2])
}

/// # Usage
///
/// [`orifice_pressure_loss`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_pressure_loss_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = orifice_pressure_loss_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(0.6, 0.01), m(5.0e3, 50.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn orifice_pressure_loss_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    c: Measured<T>,
    dp: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, c, dp]);
    orifice_pressure_loss_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`orifice_pressure_loss`] with the full gradient `[d, d_o, c, dp]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_pressure_loss_propagate;
/// let p = orifice_pressure_loss_propagate([0.1_f64, 0.05, 0.6, 5.0e3], [0.0_f64; 4], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn orifice_pressure_loss_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    corr: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [d, d_o, c, dp] = values;
    finish(
        orifice_pressure_loss(d, d_o, c, dp),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            plate_limit(d.to_f64()),
            above("c", 0.0),
            above("dp", 0.0),
        ],
        |x| {
            let [d, d_o, c, dp] = *x;
            let b = d_o / d;
            let (om4, q, cb, [om_b, q_b, cb_b], [q_c, cb_c]) = loss_terms(b, c);
            let s = q + cb;
            let f = om4 / (s * s) * dp;
            let fb = dp * (om_b / (s * s) - 2.0 * om4 * (q_b + cb_b) / (s * s * s));
            let fc = dp * (-2.0 * om4 * (q_c + cb_c) / (s * s * s));
            [-fb * b / d, fb / d, fc, f / dp]
        },
    )
}

/// # Usage
///
/// [`orifice_loss_coefficient`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_loss_coefficient_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = orifice_loss_coefficient_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(0.6, 0.01)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn orifice_loss_coefficient_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, c]);
    orifice_loss_coefficient_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`orifice_loss_coefficient`] with the full gradient `[d, d_o, c]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_loss_coefficient_propagate;
/// let p = orifice_loss_coefficient_propagate([0.1_f64, 0.05, 0.6], [0.0_f64; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn orifice_loss_coefficient_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, d_o, c] = values;
    finish(
        orifice_loss_coefficient(d, d_o, c),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            plate_limit(d.to_f64()),
            above("c", 0.0),
        ],
        |x| {
            let [d, d_o, c] = *x;
            let b = d_o / d;
            let (om4, q, cb, [om_b, q_b, cb_b], [q_c, cb_c]) = loss_terms(b, c);
            let s = q + cb;
            let den = s * cb;
            let g = om4 / den;
            let gb = om_b / den - om4 * ((q_b + cb_b) * cb + s * cb_b) / (den * den);
            let gc = -om4 * ((q_c + cb_c) * cb + s * cb_c) / (den * den);
            [-2.0 * g * gb * b / d, 2.0 * g * gb / d, 2.0 * g * gc]
        },
    )
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The free paper takes the equation from a paid document, and one constant differs (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`orifice_quarter_circle_coefficient`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_quarter_circle_coefficient_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = orifice_quarter_circle_coefficient_u(m(0.1_f64, 0.0005), m(0.05, 0.0005)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn orifice_quarter_circle_coefficient_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o]);
    orifice_quarter_circle_coefficient_propagate(v, s, None).map(|p| p.output)
}

// Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
/// Withdrawn: The free paper takes the equation from a paid document, and one constant differs (dependent form); see [docs/WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).
///
/// # Usage
///
/// [`orifice_quarter_circle_coefficient`] with the full gradient `[d, d_o]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_quarter_circle_coefficient_propagate;
/// let p = orifice_quarter_circle_coefficient_propagate([0.1_f64, 0.05], [0.0_f64; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn orifice_quarter_circle_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    corr: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [d, d_o] = values;
    finish(
        orifice_quarter_circle_coefficient(d, d_o),
        &values,
        &std_devs,
        corr,
        &[pipe_limit(d_o.to_f64()), plate_limit(d.to_f64())],
        |x| {
            let [d, d_o] = *x;
            let b = d_o / d;
            let db = (4.5252 * b - 2.32316) * b + 0.3309;
            [-db * b / d, db / d]
        },
    )
}

/// # Usage
///
/// [`orifice_coefficient_from_loss`] with an uncertainty for each input.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_coefficient_from_loss_u;
/// use ricemath_fluid_fittings::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = orifice_coefficient_from_loss_u(m(0.1_f64, 0.0005), m(0.05, 0.0005), m(10.0, 0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, or [`UncertainError::BadStdDev`].
pub fn orifice_coefficient_from_loss_u<T: Float>(
    d: Measured<T>,
    d_o: Measured<T>,
    k: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split(&[d, d_o, k]);
    orifice_coefficient_from_loss_propagate(v, s, None).map(|p| p.output)
}

/// # Usage
///
/// [`orifice_coefficient_from_loss`] with the full gradient `[d, d_o, k]`.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::orifice::orifice_coefficient_from_loss_propagate;
/// let p = orifice_coefficient_from_loss_propagate([0.1_f64, 0.05, 10.0], [0.0_f64; 3], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// - The plain function without uncertainty, and [`crate::uncertain`].
///
/// # Errors
/// The errors of the plain call, [`UncertainError::BadStdDev`] or [`UncertainError::BadCorrelation`].
pub fn orifice_coefficient_from_loss_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    corr: Option<&[[f64; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [d, d_o, k] = values;
    finish(
        orifice_coefficient_from_loss(d, d_o, k),
        &values,
        &std_devs,
        corr,
        &[
            pipe_limit(d_o.to_f64()),
            plate_limit(d.to_f64()),
            above("k", 0.0),
        ],
        |x| {
            let [d, d_o, k] = *x;
            let b = d_o / d;
            let b4 = libm::pow(b, 4.0);
            let c = libm::sqrt((1.0 - b4) / (b4 * (k + 2.0 * libm::sqrt(k))));
            let db = 0.5 * c * (-4.0 * libm::pow(b, 3.0) / (1.0 - b4) - 4.0 / b);
            let dk = -0.5 * c * (1.0 + 1.0 / libm::sqrt(k)) / (k + 2.0 * libm::sqrt(k));
            [-db * b / d, db / d, dk]
        },
    )
}
