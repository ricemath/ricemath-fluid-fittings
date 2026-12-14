//! AVX2 lane kernels: 4 lanes of `f64` or 8 lanes of `f32`.
//!
//! Each lane does the operations of the scalar function in the same order. There is no fused
//! multiply-add: the kernels enable `avx2` only. A lane that fails a check, or has a result
//! that is not finite, runs the scalar function, so its error is the scalar error.

use crate::batch::Op;
use crate::error::Error;
use crate::float::Float;
use core::arch::x86_64::{
    _CMP_GE_OQ, _CMP_GT_OQ, _CMP_LE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_and_pd, _mm256_and_ps,
    _mm256_andnot_pd, _mm256_andnot_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd,
    _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd, _mm256_storeu_ps,
    _mm256_sub_pd, _mm256_sub_ps,
};

/// Makes the kernel, its safe wrapper and the driver for one lane type.
macro_rules! kernel {
    ($t:ty, $n:expr, $kern:ident, $wrap:ident, $drive:ident, $ld:ident, $st:ident, $set:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $cmp:ident, $and:ident, $andnot:ident,
     $mask:ident) => {
        /// The vector part. Gives the bit mask of the lanes with a finite result and valid input.
        #[target_feature(enable = "avx2")]
        fn $kern(op: Op, a: &[$t; $n], b: &[$t; $n], c: &[$t; $n], r: &mut [$t; $n]) -> i32 {
            // SAFETY: `a`, `b` and `c` point to `$n` lanes; the unaligned load reads only these.
            let x = unsafe { $ld(a.as_ptr()) };
            // SAFETY: as above, for `b`.
            let y = unsafe { $ld(b.as_ptr()) };
            // SAFETY: as above, for `c`.
            let w = unsafe { $ld(c.as_ptr()) };
            let (zero, one, max) = ($set(0.0), $set(1.0), $set(<$t>::MAX));
            let sign = $set(-0.0);
            let pos = |v| $and($cmp::<_CMP_GT_OQ>(v, zero), $cmp::<_CMP_LE_OQ>(v, max));
            let non_neg = |v| $and($cmp::<_CMP_GE_OQ>(v, zero), $cmp::<_CMP_LE_OQ>(v, max));
            let fin = |v| $cmp::<_CMP_LE_OQ>($andnot(sign, v), max);
            let (ok, res) = match op {
                Op::ExpansionSudden => {
                    let beta = $div(x, y);
                    let om = $div($sub(y, x), y);
                    let om2 = $mul(om, $add($mul(one, beta), one));
                    let ok = $and($and(pos(x), pos(y)), $cmp::<_CMP_LE_OQ>(x, y));
                    (ok, $mul(om2, om2))
                }
                Op::ChangeKBasis => {
                    let q = $div(w, y);
                    let s = $mul(q, q);
                    let ok = $and($and(non_neg(x), pos(y)), pos(w));
                    (ok, $mul(x, $mul(s, s)))
                }
                Op::PressureDrop => {
                    let ok = $and($and(non_neg(x), pos(y)), fin(w));
                    (ok, $mul($mul($mul(x, y), $mul(w, w)), $set(0.5)))
                }
                Op::KFromPressureDrop => {
                    let nz = $cmp::<_CMP_GT_OQ>($andnot(sign, w), zero);
                    let ok = $and($and(non_neg(x), pos(y)), $and(fin(w), nz));
                    (ok, $div($mul(x, $set(2.0)), $mul(y, $mul(w, w))))
                }
            };
            // SAFETY: `r` has room for `$n` lanes; the unaligned store writes only these.
            unsafe { $st(r.as_mut_ptr(), res) };
            $mask($and(ok, fin(res)))
        }

        fn $wrap(op: Op, a: &[$t; $n], b: &[$t; $n], c: &[$t; $n], r: &mut [$t; $n]) -> i32 {
            // SAFETY: `drive` runs only after the run-time check found AVX2 (`simd::active`).
            unsafe { $kern(op, a, b, c, r) }
        }

        /// Runs the lanes of one call: full chunks by the vector kernel, the rest by `f`.
        pub(super) fn $drive<T: Float>(
            op: Op,
            ins: [&[T]; 3],
            out: &mut [Result<T, Error>],
            f: &dyn Fn(T, T, T) -> Result<T, Error>,
        ) {
            let [a, b, c] = ins;
            let to_arr = |s: &[T]| -> [$t; $n] {
                core::array::from_fn(|i| {
                    s.get(i)
                        .map_or(0.0, |v| <$t as Float>::from_f64(v.to_f64()))
                })
            };
            let chunks = out
                .chunks_mut($n)
                .zip(a.chunks($n))
                .zip(b.chunks($n))
                .zip(c.chunks($n));
            for (((o, x), y), z) in chunks {
                let mut r = [0.0; $n];
                let full = o.len() == $n;
                let mut bits = if full {
                    $wrap(op, &to_arr(x), &to_arr(y), &to_arr(z), &mut r)
                } else {
                    0
                };
                let lanes = o.iter_mut().zip(x).zip(y).zip(z).zip(r);
                for ((((slot, &p), &q), &s), v) in lanes {
                    *slot = if bits & 1 == 1 {
                        Ok(T::from_f64(<$t as Float>::to_f64(v)))
                    } else {
                        f(p, q, s)
                    };
                    bits >>= 1;
                }
            }
        }
    };
}

kernel!(
    f64,
    4,
    k_f64,
    w_f64,
    drive_f64,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_cmp_pd,
    _mm256_and_pd,
    _mm256_andnot_pd,
    _mm256_movemask_pd
);
kernel!(
    f32,
    8,
    k_f32,
    w_f32,
    drive_f32,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_cmp_ps,
    _mm256_and_ps,
    _mm256_andnot_ps,
    _mm256_movemask_ps
);
