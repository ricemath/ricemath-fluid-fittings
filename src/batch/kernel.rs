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
    let chunks = out
        .chunks_mut(CHUNK)
        .zip(a.chunks(CHUNK))
        .zip(b.chunks(CHUNK));
    for ((o, x), y) in chunks {
        for ((slot, &p), &q) in o.iter_mut().zip(x).zip(y) {
            *slot = f(p, q);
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
    let chunks = out
        .chunks_mut(CHUNK)
        .zip(a.chunks(CHUNK))
        .zip(b.chunks(CHUNK));
    for (((o, x), y), z) in chunks.zip(c.chunks(CHUNK)) {
        for (((slot, &p), &q), &r) in o.iter_mut().zip(x).zip(y).zip(z) {
            *slot = f(p, q, r);
        }
    }
}
