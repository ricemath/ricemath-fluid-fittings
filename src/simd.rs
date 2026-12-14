//! The SIMD kernels of the batch functions and the choice of the kernel at run time.

use crate::batch::Op;
use crate::error::Error;
use crate::float::Float;

#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics need unsafe; each block has a SAFETY comment"
)]
mod x86_64;

#[cfg(feature = "std")]
std::thread_local! {
    static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Forces the scalar kernel (`true`) or lets the run-time check choose (`false`).
///
/// # Usage
///
/// A test hook. It acts on the calling thread only.
///
/// # Examples
///
/// ```
/// ricemath_fluid_fittings::force_scalar_kernel(true);
/// assert_eq!(ricemath_fluid_fittings::batch_kernel(), "scalar");
/// ricemath_fluid_fittings::force_scalar_kernel(false);
/// ```
///
/// # See also
///
/// - [`batch_kernel`](crate::batch_kernel): the name of the kernel in use.
#[cfg(feature = "std")]
pub fn force_scalar_kernel(force: bool) {
    FORCE_SCALAR.with(|f| f.set(force));
}

fn forced() -> bool {
    #[cfg(feature = "std")]
    {
        FORCE_SCALAR.with(core::cell::Cell::get)
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

fn detected() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        cfg!(target_feature = "avx2")
    }
}

/// True when the AVX2 kernel runs.
pub(crate) fn active() -> bool {
    detected() && !forced()
}

/// Runs the AVX2 kernel when it is active. Gives `false` (and writes nothing) when it is not.
pub(crate) fn run<T: Float>(
    op: Op,
    ins: [&[T]; 3],
    out: &mut [Result<T, Error>],
    f: &dyn Fn(T, T, T) -> Result<T, Error>,
) -> bool {
    if !active() {
        return false;
    }
    if T::MANTISSA_DIGITS == 53 {
        x86_64::drive_f64(op, ins, out, f);
    } else {
        x86_64::drive_f32(op, ins, out, f);
    }
    true
}
