//! The lane kernels of the batch functions. The scalar kernel calls the scalar function for
//! each lane. With the feature `simd` on `x86_64`, an AVX2 kernel runs when the processor has it.

use crate::error::Error;
use crate::float::Float;

/// The widest chunk of lanes that the scalar kernel handles in one step.
pub(super) const CHUNK: usize = 64;

/// The batch function that a kernel runs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    /// `expansion_sudden`.
    ExpansionSudden,
    /// `change_k_basis`.
    ChangeKBasis,
    /// `pressure_drop`.
    PressureDrop,
    /// `k_from_pressure_drop`.
    KFromPressureDrop,
}

/// The name of the kernel in use: `"avx2"` or `"scalar"`.
///
/// The AVX2 kernel needs the feature `simd`, an `x86_64` processor with AVX2 (checked at run
/// time with `std`, at build time without it) and no call of `force_scalar_kernel`.
///
/// # Usage
///
/// Use to see which kernel the batch functions run.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_fluid_fittings::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`expansion_sudden_batch`](crate::expansion_sudden_batch): a batch function.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::active() {
        return "avx2";
    }
    "scalar"
}

/// Runs a function of two arguments over the lanes.
pub(super) fn run2<T: Float>(
    op: Op,
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::run(op, [a, b, b], out, &|p, q, _| f(p, q)) {
        return;
    }
    let _ = op;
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

/// Runs a function of three arguments over the lanes.
pub(super) fn run3<T: Float>(
    op: Op,
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::run(op, [a, b, c], out, &f) {
        return;
    }
    let _ = op;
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
