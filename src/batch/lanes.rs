//! The batch functions: length checks, then the scalar lane kernel.

use super::{BatchError, Op, kernel};
use crate::basis::{change_k_basis, k_from_pressure_drop, pressure_drop};
use crate::error::Error;
use crate::expansion::expansion_sudden;
use crate::float::Float;

fn same_len(n: usize, lens: &[usize]) -> Result<(), BatchError> {
    match lens.iter().find(|&&l| l != n) {
        Some(&found) => Err(BatchError::LengthMismatch { expected: n, found }),
        None => Ok(()),
    }
}

/// [`expansion_sudden`] for each lane of `d1` and `d2`.
///
/// # Usage
///
/// Use for many lanes in one call. Each lane follows the rules of [`expansion_sudden`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `d2` or `out` has not the length of `d1`. The error of
/// each lane is in `out`, as the scalar function gives it.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{expansion_sudden_batch, Error};
/// let mut out = [Err(Error::NoValue { reason: "" }); 2];
/// expansion_sudden_batch(&[0.05_f64, 0.1], &[0.1, 0.1], &mut out).unwrap();
/// assert_eq!(out[0], Ok(0.5625));
/// assert_eq!(out[1], Ok(0.0));
/// ```
///
/// # See also
///
/// - [`expansion_sudden`]: the scalar function.
pub fn expansion_sudden_batch<T: Float>(
    d1: &[T],
    d2: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(d1.len(), &[d2.len(), out.len()])?;
    kernel::run2(Op::ExpansionSudden, d1, d2, out, expansion_sudden::<T>);
    Ok(())
}

/// [`change_k_basis`] for each lane of `k1`, `d1` and `d2`.
///
/// # Usage
///
/// Use for many lanes in one call. Each lane follows the rules of [`change_k_basis`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when a slice has not the length of `k1`. The error of each
/// lane is in `out`, as the scalar function gives it.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{change_k_basis_batch, Error};
/// let mut out = [Err(Error::NoValue { reason: "" }); 1];
/// change_k_basis_batch(&[1.0_f64], &[1.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(1.0));
/// ```
///
/// # See also
///
/// - [`change_k_basis`]: the scalar function.
pub fn change_k_basis_batch<T: Float>(
    k1: &[T],
    d1: &[T],
    d2: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(k1.len(), &[d1.len(), d2.len(), out.len()])?;
    kernel::run3(Op::ChangeKBasis, k1, d1, d2, out, change_k_basis::<T>);
    Ok(())
}

/// [`pressure_drop`] for each lane of `k`, `rho` and `v`.
///
/// # Usage
///
/// Use for many lanes in one call. Each lane follows the rules of [`pressure_drop`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when a slice has not the length of `k`. The error of each
/// lane is in `out`, as the scalar function gives it.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{pressure_drop_batch, Error};
/// let mut out = [Err(Error::NoValue { reason: "" }); 1];
/// pressure_drop_batch(&[2.0_f64], &[1000.0], &[3.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(9000.0));
/// ```
///
/// # See also
///
/// - [`pressure_drop`]: the scalar function.
pub fn pressure_drop_batch<T: Float>(
    k: &[T],
    rho: &[T],
    v: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(k.len(), &[rho.len(), v.len(), out.len()])?;
    kernel::run3(Op::PressureDrop, k, rho, v, out, pressure_drop::<T>);
    Ok(())
}

/// [`k_from_pressure_drop`] for each lane of `dp`, `rho` and `v`.
///
/// # Usage
///
/// Use for many lanes in one call. Each lane follows the rules of [`k_from_pressure_drop`].
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when a slice has not the length of `dp`. The error of each
/// lane is in `out`, as the scalar function gives it.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_fittings::{k_from_pressure_drop_batch, Error};
/// let mut out = [Err(Error::NoValue { reason: "" }); 1];
/// k_from_pressure_drop_batch(&[9000.0_f64], &[1000.0], &[3.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(2.0));
/// ```
///
/// # See also
///
/// - [`k_from_pressure_drop`]: the scalar function.
pub fn k_from_pressure_drop_batch<T: Float>(
    dp: &[T],
    rho: &[T],
    v: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(dp.len(), &[rho.len(), v.len(), out.len()])?;
    kernel::run3(
        Op::KFromPressureDrop,
        dp,
        rho,
        v,
        out,
        k_from_pressure_drop::<T>,
    );
    Ok(())
}
