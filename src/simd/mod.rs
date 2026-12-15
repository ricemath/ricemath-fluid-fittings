//! Optional SIMD dispatch. Scalar functions define the result of each lane.

#[cfg(target_arch = "x86_64")]
mod x86_64;

use crate::batch::Op;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        // The build-time test hook keeps dispatch free of allocation.
        std::is_x86_feature_detected!("avx2") && option_env!("RICEMATH_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        false
    }
}

pub(crate) fn run<T: crate::Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, crate::Error>],
    op: Op,
) -> usize {
    #[cfg(target_arch = "x86_64")]
    if available() {
        return x86_64::run(a, b, c, out, op);
    }
    let _ = (a, b, c, out, op);
    0
}
