//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] number
//! (value and standard deviation) for each real input and gives an [`Uncertain`] result. The
//! value has the same bits as the plain result. The standard deviation comes from the exact
//! partial derivatives: variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.
//! The types are shared by the ricemath libraries: they are the types of `ricemath_core::measured`.
//! The calculation is in `f64`; an `f32` result is rounded once at the end.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

// The uncertain forms live in a folder: the Go parity test reads only `src/*.rs`.
pub(crate) mod basis_u;
pub(crate) mod bend_u;
pub(crate) mod contraction_u;
pub(crate) mod diffuser_u;
pub(crate) mod dual;
pub(crate) mod entrance_u;
pub(crate) mod expansion_u;
pub(crate) mod flow_u;
pub(crate) mod nozzle_u;
pub(crate) mod orifice_u;
pub(crate) mod seam;
pub(crate) mod valve_u;

// The measured-value types are shared by the ricemath libraries: they live in `ricemath-core`.
pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// Why.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave an error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the result and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The result.
    pub output: Uncertain<T>,
    /// The partial derivative for each input, also for an exact input.
    pub gradient: [T; N],
}

/// The range of one input: bounds that are not allowed to be crossed (open or closed).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limit {
    pub name: &'static str,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
}

/// A range with a lower bound only.
pub(crate) const fn above(name: &'static str, lo: f64) -> Limit {
    Limit {
        name,
        lo: Some(lo),
        hi: None,
    }
}

/// A range without bounds.
pub(crate) const fn free(name: &'static str) -> Limit {
    Limit {
        name,
        lo: None,
        hi: None,
    }
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for (i, row) in r.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if !x.is_finite() || x.abs() > 1.0 + 1e-12 {
                return bad("has an entry that is not in [-1, 1]");
            }
            let mirror = r.get(j).and_then(|c| c.get(i)).copied().unwrap_or(f64::NAN);
            if (x - mirror).abs() > 1e-12 {
                return bad("is not symmetric");
            }
            if i == j && (x - 1.0).abs() > 1e-12 {
                return bad("has a diagonal other than 1");
            }
        }
    }
    // Cholesky with a tolerance: a zero pivot needs a zero rest of its column.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = r.get(j).and_then(|c| c.get(j)).copied().unwrap_or(1.0);
        for k in 0..j {
            let v = l.get(j).and_then(|c| c.get(k)).copied().unwrap_or(0.0);
            d -= v * v;
        }
        if d < -1e-10 {
            return bad("is not positive semidefinite");
        }
        let piv = if d > 1e-12 { libm::sqrt(d) } else { 0.0 };
        for i in j..N {
            let mut s = r.get(i).and_then(|c| c.get(j)).copied().unwrap_or(0.0);
            for k in 0..j {
                let a = l.get(i).and_then(|c| c.get(k)).copied().unwrap_or(0.0);
                let b = l.get(j).and_then(|c| c.get(k)).copied().unwrap_or(0.0);
                s -= a * b;
            }
            let v = if piv > 0.0 {
                s / piv
            } else if s.abs() > 1e-9 {
                return bad("is not positive semidefinite");
            } else {
                0.0
            };
            if let Some(cell) = l.get_mut(i).and_then(|c| c.get_mut(j)) {
                *cell = v;
            }
        }
    }
    Ok(())
}

/// Standard deviation of a linear form, retaining the ordinary finite evaluation order.
fn std_dev<const N: usize>(g: &[f64; N], u: &[f64; N], corr: Option<&[[f64; N]; N]>) -> f64 {
    let mut var = 0.0_f64;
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
            if ui == 0.0 || uj == 0.0 || r == 0.0 {
                continue;
            }
            var += gi * gj * ui * uj * r;
        }
    }
    if var.is_finite() {
        return libm::sqrt(var.max(0.0));
    }
    let mut m = 0.0_f64;
    for i in 0..N {
        let product = g.get(i).copied().unwrap_or(0.0) * u.get(i).copied().unwrap_or(0.0);
        m = m.max(product.abs());
    }
    if !m.is_finite() || m == 0.0 {
        return f64::NAN;
    }
    let mut scaled_var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            let r = match corr {
                Some(matrix) => matrix
                    .get(i)
                    .and_then(|row| row.get(j))
                    .copied()
                    .unwrap_or(0.0),
                None => f64::from(u8::from(i == j)),
            };
            let ui = u.get(i).copied().unwrap_or(0.0);
            let uj = u.get(j).copied().unwrap_or(0.0);
            if ui == 0.0 || uj == 0.0 || r == 0.0 {
                continue;
            }
            let gi = g.get(i).copied().unwrap_or(0.0);
            let gj = g.get(j).copied().unwrap_or(0.0);
            scaled_var += (gi * ui / m) * (gj * uj / m) * r;
        }
    }
    if !scaled_var.is_finite() {
        return f64::NAN;
    }
    m * libm::sqrt(scaled_var.max(0.0))
}

/// The shared tail of every `_propagate` function.
///
/// `plain` is the result of the plain call on the nominal values (it fixes the bits of the
/// value and the range checks), `grad` the exact gradient in `f64`.
pub(crate) fn finish<T: Float, const N: usize>(
    plain: Result<T, Error>,
    values: &[T; N],
    std_devs: &[T; N],
    corr: Option<&[[f64; N]; N]>,
    limits: &[Limit; N],
    grad: impl FnOnce(&[f64; N]) -> [f64; N],
) -> Result<Propagated<T, N>, UncertainError> {
    for (s, lim) in std_devs.iter().zip(limits) {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: lim.name });
        }
    }
    if let Some(r) = corr {
        check_correlation(r)?;
    }
    let value = plain?;
    let mut x = [0.0_f64; N];
    let mut u = [0.0_f64; N];
    for (dst, v) in x.iter_mut().zip(values) {
        *dst = v.to_f64();
    }
    for (dst, v) in u.iter_mut().zip(std_devs) {
        *dst = v.to_f64();
    }
    let g = grad(&x);
    let sd = std_dev(&g, &u, corr);
    if !sd.is_finite() || g.iter().any(|d| !d.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the slope is not finite",
        }));
    }
    let mut warning = None;
    for ((xv, uv), lim) in x.iter().zip(&u).zip(limits) {
        if *uv > 0.0 {
            let low = lim.lo.is_some_and(|lo| xv - 2.0 * uv < lo);
            let high = lim.hi.is_some_and(|hi| xv + 2.0 * uv > hi);
            if (low || high) && warning.is_none() {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: lim.name,
                });
            }
        }
    }
    let mut gradient = [T::ZERO; N];
    for (dst, d) in gradient.iter_mut().zip(&g) {
        *dst = T::from_f64(*d);
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        gradient,
    })
}

/// Splits `[Measured; N]` into arrays of values and standard deviations.
pub(crate) fn split<T: Float, const N: usize>(m: &[Measured<T>; N]) -> ([T; N], [T; N]) {
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    for ((a, b), x) in v.iter_mut().zip(s.iter_mut()).zip(m) {
        *a = x.value();
        *b = x.std_dev();
    }
    (v, s)
}

#[cfg(test)]
mod overflow_tests {
    use super::std_dev;

    #[test]
    fn overflow_does_not_turn_uncertainty_into_zero() {
        let ordinary = std_dev(&[2.0, 1.0], &[0.0, 3.0], None);
        assert_eq!(ordinary, 3.0);
        let exact_huge_slope = std_dev(&[1e200, 1.0], &[0.0, 1.0], None);
        assert_eq!(exact_huge_slope, 1.0);
        let corr = [[1.0, -0.5], [-0.5, 1.0]];
        let large_correlated = std_dev(&[1e200, 1e200], &[1.0, 1.0], Some(&corr));
        assert!((large_correlated / 1e200 - 1.0).abs() < 1e-15);
    }
}
