//! AVX2 arithmetic in scalar operation order. No fused operations.

use super::Op;
use crate::error::{check_finite, check_non_negative, check_positive, ratio, value};
use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

fn finish<T: Float>(op: Op, a: T, b: T, c: T, result: T) -> Result<T, Error> {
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

macro_rules! kernel {
    ($name:ident, $ty:ty, $n:literal, $load:ident, $store:ident,
     $set:ident, $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(a: &[T], b: &[T], c: &[T], op: Op) -> [$ty; $n] {
            // SAFETY: run supplies a full vector of the matching sealed Float type.
            let x = unsafe { $load(a.as_ptr().cast::<$ty>()) };
            // SAFETY: run supplies a full vector of the matching sealed Float type.
            let y = unsafe { $load(b.as_ptr().cast::<$ty>()) };
            // SAFETY: run supplies a full vector of the matching sealed Float type.
            let z = unsafe { $load(c.as_ptr().cast::<$ty>()) };
            let r = match op {
                Op::Expansion => {
                    let beta = $div(x, y);
                    let one_minus = $div($sub(y, x), y);
                    let sum = $add($mul($set(1.0), beta), $set(1.0));
                    let t = $mul(one_minus, sum);
                    $mul(t, t)
                }
                Op::Basis => {
                    let r = $div(z, y);
                    let s = $mul(r, r);
                    $mul(x, $mul(s, s))
                }
                Op::Pressure => $mul($mul($mul(x, y), $mul(z, z)), $set(0.5)),
                Op::Inverse => $div($mul(x, $set(2.0)), $mul(y, $mul(z, z))),
            };
            let mut result = [0.0; $n];
            // SAFETY: result has one full vector of writable, unaligned storage.
            unsafe {
                $store(result.as_mut_ptr(), r);
            }
            result
        }
    };
}
kernel!(
    calc64,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
kernel!(
    calc32,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);

pub(super) fn run<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    op: Op,
) -> usize {
    let wide = T::MANTISSA_DIGITS == 53;
    let width = if wide { 4 } else { 8 };
    let mut done = 0;
    for (((x, y), z), slots) in a
        .chunks_exact(width)
        .zip(b.chunks_exact(width))
        .zip(c.chunks_exact(width))
        .zip(out.chunks_exact_mut(width))
    {
        let mut result = [T::ZERO; 8];
        if wide {
            // SAFETY: available checked AVX2. Float is sealed; 53 bits means f64.
            let values = unsafe { calc64(x, y, z, op) };
            for (r, v) in result.iter_mut().zip(values) {
                *r = T::from_f64(v);
            }
        } else {
            // SAFETY: available checked AVX2. Float is sealed; 24 bits means f32.
            let values = unsafe { calc32(x, y, z, op) };
            for (r, v) in result.iter_mut().zip(values) {
                *r = T::from_f64(f64::from(v));
            }
        }
        for ((((slot, &p), &q), &r), v) in slots.iter_mut().zip(x).zip(y).zip(z).zip(result) {
            *slot = finish(op, p, q, r, v);
        }
        done += width;
    }
    done
}
