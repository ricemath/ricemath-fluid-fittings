//! The scalar lane kernels of the batch functions: each lane calls the scalar function.

use crate::error::Error;
use crate::float::Float;

/// The widest chunk of lanes that a kernel handles in one step.
pub(super) const CHUNK: usize = 64;

/// The name of the kernel in use. This build has the scalar kernel only.
///
/// # Usage
///
/// Use to see which kernel the batch functions run.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_fluid_fittings::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// - [`expansion_sudden_batch`](crate::expansion_sudden_batch): a batch function.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Runs a function of two arguments over the lanes, `CHUNK` lanes at a time.
pub(super) fn run2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    for (i, chunk) in out.chunks_mut(CHUNK).enumerate() {
        let base = i * CHUNK;
        for (j, slot) in chunk.iter_mut().enumerate() {
            *slot = f(a[base + j], b[base + j]);
        }
    }
}

/// Runs a function of three arguments over the lanes, `CHUNK` lanes at a time.
pub(super) fn run3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
) {
    for (i, chunk) in out.chunks_mut(CHUNK).enumerate() {
        let base = i * CHUNK;
        for (j, slot) in chunk.iter_mut().enumerate() {
            *slot = f(a[base + j], b[base + j], c[base + j]);
        }
    }
}
