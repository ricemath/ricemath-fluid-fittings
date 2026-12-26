//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, or outside the domain of the function (for
    /// example a diameter that is not greater than 0, or an outlet diameter larger than the
    /// inlet diameter of a contraction).
    InvalidInput {
        /// The name of the argument, as in the signature (`"d1"`, `"angle"`, `"k"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the result is not a finite value of the type (an
    /// overflow).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration (the flow solution of a meter) did not meet its stop rule within its limit
    /// of steps.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and greater than 0",
        })
    }
}

/// Checks that `v` is finite and at least 0 (`-0.0` is 0).
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and at least 0",
        })
    }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// The error of every withdrawn function. See `docs/WITHDRAWN.md`.
pub(crate) const fn withdrawn() -> Error {
    Error::NoValue {
        reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md",
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

/// The ratio `beta = small / large` of two diameters, and `1 - beta` without cancellation.
///
/// `one_minus = (large - small) / large`: when `small` is near `large`, the difference is
/// exact (Sterbenz), so `1 - beta` keeps its relative accuracy also when `beta` is within a
/// few units of 1. Design point G5 (`PLAN.md`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ratio<T> {
    /// `small / large`, in `[0, 1]`.
    pub(crate) beta: T,
    /// `1 - beta`, computed as `(large - small) / large`.
    pub(crate) one_minus: T,
}

impl<T: Float> Ratio<T> {
    /// `1 - beta^n` for `n >= 1`, as `(1 - beta) (1 + beta + ... + beta^(n-1))` (Horner).
    pub(crate) fn one_minus_pow(&self, n: u32) -> T {
        let mut sum = T::ONE;
        for _ in 1..n {
            sum = sum * self.beta + T::ONE;
        }
        self.one_minus * sum
    }
}

/// Checks two diameters, `small` and `large` (each finite and greater than 0, and `small <=
/// large`), and gives their [`Ratio`]. The error names `small_name` when `small > large`.
pub(crate) fn ratio<T: Float>(
    small_name: &'static str,
    small: T,
    large_name: &'static str,
    large: T,
) -> Result<Ratio<T>, Error> {
    check_positive(small_name, small)?;
    check_positive(large_name, large)?;
    if small > large {
        return Err(Error::InvalidInput {
            name: small_name,
            reason: "must not be larger than the other diameter",
        });
    }
    Ok(Ratio {
        beta: small / large,
        one_minus: (large - small) / large,
    })
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_non_negative, check_positive, ratio, value};

    #[test]
    fn checks() {
        assert_eq!(check_positive("d", 2.5_f64), Ok(()));
        assert!(matches!(
            check_positive("d", 0.0_f64),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(check_positive("d", f32::NAN).is_err());
        assert!(check_positive("d", f64::INFINITY).is_err());
        assert_eq!(check_non_negative("x", 0.0_f32), Ok(()));
        assert_eq!(check_non_negative("x", -0.0_f64), Ok(()));
        assert!(matches!(
            check_non_negative("x", -1e-300_f64),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(check_finite("v", -3.0_f64), Ok(()));
        assert!(check_finite("v", f64::NEG_INFINITY).is_err());
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[test]
    fn ratios() {
        let r = ratio("d1", 0.5_f64, "d2", 2.0).unwrap();
        assert_eq!(r.beta.to_bits(), 0.25_f64.to_bits());
        assert_eq!(r.one_minus.to_bits(), 0.75_f64.to_bits());
        assert_eq!(r.one_minus_pow(2).to_bits(), 0.9375_f64.to_bits());
        let near = 1.0 - libm::ldexp(1.0, -40);
        let r = ratio("d1", near, "d2", 1.0_f64).unwrap();
        assert_eq!(r.one_minus.to_bits(), libm::ldexp(1.0, -40).to_bits());
        assert!(matches!(
            ratio("d1", 2.0_f64, "d2", 1.0),
            Err(Error::InvalidInput { name: "d1", .. })
        ));
        assert!(matches!(
            ratio("d1", 1.0_f32, "d2", f32::NAN),
            Err(Error::InvalidInput { name: "d2", .. })
        ));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "d",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input d: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
