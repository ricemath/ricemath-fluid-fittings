//! Batch dispatch and scalar tails. Scalar functions define each lane.

use crate::error::Error;
use crate::float::Float;

/// Tells you which kernel the batch functions use.
///
/// The kernel in use. NEON needs `simd` on ARM64. On x86-64 it is always `scalar`: the AVX2 kernels were slower than the plain batch and were removed.
///
/// # Usage
///
/// Use to see which kernel the batch functions run.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_fluid_fittings::batch_kernel()));
/// ```
///
/// # How it fits
///
/// Read it before you time the [batch functions](#expansion_sudden_batch), for example
/// [`pressure_drop_batch`](crate::pressure_drop_batch).
///
/// # See also
///
/// - [`expansion_sudden_batch`](crate::expansion_sudden_batch): a batch function.
/// # References
///
/// definition in this repository. Method: `docs/methods/batch.md#batch_kernel`. Status: complete.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// Runs a function of two arguments over the lanes, with scalar tails.
pub(super) fn run2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    #[cfg(feature = "simd")]
    let done = crate::simd::run(a, b, b, out, super::Op::Expansion);
    #[cfg(not(feature = "simd"))]
    let done = 0;
    let chunks = out
        .iter_mut()
        .skip(done)
        .zip(a.iter().skip(done))
        .zip(b.iter().skip(done));
    for ((slot, &p), &q) in chunks {
        *slot = f(p, q);
    }
}

/// Runs a function of three arguments over the lanes, with scalar tails.
pub(super) fn run3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
    operation: super::Op,
) {
    #[cfg(feature = "simd")]
    let done = crate::simd::run(a, b, c, out, operation);
    #[cfg(not(feature = "simd"))]
    let done = {
        let _ = operation;
        0
    };
    let chunks = out
        .iter_mut()
        .skip(done)
        .zip(a.iter().skip(done))
        .zip(b.iter().skip(done));
    for (((slot, &p), &q), &r) in chunks.zip(c.iter().skip(done)) {
        *slot = f(p, q, r);
    }
}
