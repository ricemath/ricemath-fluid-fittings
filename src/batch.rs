//! Batch functions: slices in, slices out, one result per lane.
//!
//! Each lane has the same bits, or the same [`Error`], as the scalar function for that
//! element. The input slices and the output slice must have one length. When they do not, the
//! function returns [`BatchError::LengthMismatch`] and writes nothing. The `simd` feature enables NEON on ARM64 and AVX2 with runtime detection under `std`.
//!
//! Chosen: `expansion_sudden`, `change_k_basis`, `pressure_drop` and `k_from_pressure_drop`
//! (a fixed sequence of multiply, divide and subtract). Left out: the valve conversions (one
//! multiply, nothing to gain), the orifice and nozzle coefficients (time is in `pow`, `exp`
//! and `ln`), the flow solution (iteration with a stop rule) and the bends, contractions and
//! diffusers (branches and `tan` or `sin`).

use core::fmt;

#[cfg(doc)]
use crate::error::Error;

mod kernel;
mod lanes;

#[derive(Clone, Copy)]
pub(crate) enum Op {
    #[cfg(feature = "simd")]
    Expansion,
    Basis,
    Pressure,
    Inverse,
}

pub use kernel::batch_kernel;
pub use lanes::{
    change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch,
};

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice has a length that differs from the length of the first input slice.
    LengthMismatch {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice that differs.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, found } => {
                write!(f, "slice length {found} differs from {expected}")
            }
        }
    }
}

#[cfg(feature = "std")]
impl core::error::Error for BatchError {}
