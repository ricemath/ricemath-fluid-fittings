//! NEON arithmetic in scalar operation order. No fused operations.

use super::{Op, finish};
use crate::{Error, Float};
use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

macro_rules! kernel {
    ($name:ident, $ty:ty, $n:literal, $load:ident, $store:ident,
     $set:ident, $add:ident, $sub:ident, $mul:ident, $div:ident) => {
        #[target_feature(enable = "neon")]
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
    2,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64
);
kernel!(
    calc32,
    f32,
    4,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32
);

pub(super) fn run<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    op: Op,
) -> usize {
    let wide = T::MANTISSA_DIGITS == 53;
    let width = if wide { 2 } else { 4 };
    let mut done = 0;
    for (((x, y), z), slots) in a
        .chunks_exact(width)
        .zip(b.chunks_exact(width))
        .zip(c.chunks_exact(width))
        .zip(out.chunks_exact_mut(width))
    {
        let mut result = [T::ZERO; 4];
        if wide {
            // SAFETY: AArch64 always has NEON. Float is sealed; 53 bits means f64.
            let values = unsafe { calc64(x, y, z, op) };
            for (r, v) in result.iter_mut().zip(values) {
                *r = T::from_f64(v);
            }
        } else {
            // SAFETY: AArch64 always has NEON. Float is sealed; 24 bits means f32.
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
