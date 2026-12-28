//! Optional SIMD dispatch. Scalar functions define the result of each lane.

#[cfg(target_arch = "aarch64")]
mod aarch64;

use crate::batch::Op;
#[cfg(target_arch = "aarch64")]
use crate::error::{check_finite, check_non_negative, check_positive, ratio, value};
use crate::{Error, Float};

pub(crate) fn available() -> bool {
    // x86-64: the AVX2 kernels were slower than the scalar batch and were removed.
    #[cfg(target_arch = "aarch64")]
    {
        option_env!("RICEMATH_FORCE_SCALAR").is_none()
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        false
    }
}

pub(crate) fn run<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    op: Op,
) -> usize {
    #[cfg(target_arch = "aarch64")]
    if available() {
        return aarch64::run(a, b, c, out, op);
    }
    let _ = (a, b, c, out, op);
    0
}

#[cfg(target_arch = "aarch64")]
pub(super) fn finish<T: Float>(op: Op, a: T, b: T, c: T, result: T) -> Result<T, Error> {
    match op {
        Op::Expansion => {
            ratio("d1", a, "d2", b)?;
        }
        Op::Basis => {
            check_non_negative("k1", a)?;
            check_positive("d1", b)?;
            check_positive("d2", c)?;
        }
        Op::Pressure | Op::Inverse => {
            check_non_negative(
                if matches!(op, Op::Pressure) {
                    "k"
                } else {
                    "dp"
                },
                a,
            )?;
            check_positive("rho", b)?;
            check_finite("v", c)?;
            if matches!(op, Op::Inverse) && c.abs() <= T::ZERO {
                return Err(Error::InvalidInput {
                    name: "v",
                    reason: "must not be 0",
                });
            }
        }
    }
    value(result)
}
