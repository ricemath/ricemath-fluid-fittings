//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The sine of an angle in radians (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine of an angle in radians (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent of an angle in radians (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $pi:expr, $from:path, $to:path, $sqrt:path, $exp:path, $expm1:path,
     $ln:path, $ln1p:path, $pow:path, $sin:path, $cos:path, $tan:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0x7ff {
        // Preserve the high payload bits and quiet a NaN, as a narrowing cast does.
        0x7f80_0000
            | if fraction == 0 {
                0
            } else {
                (fraction >> 29) | 0x0040_0000
            }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent >= 897 {
        // Rebase the exponent (1023 to 127); rounding can carry into it.
        ((exponent - 896) << 23) + round_shift_even(fraction, 29)
    } else if exponent >= 873 {
        // Subnormals retain the hidden bit and need an exponent-dependent shift.
        round_shift_even(fraction | (1 << 52), 926 - exponent)
    } else {
        0
    };
    // The assembled representation fits in 32 bits; extract it without a cast.
    let [a, b, c, d, ..] = (sign | magnitude).to_le_bytes();
    f32::from_le_bytes([a, b, c, d])
}

/// Discard low bits, rounding to nearest with ties to even (29 <= shift <= 53).
fn round_shift_even(value: u64, shift: u64) -> u64 {
    let retained = value >> shift;
    let discarded = value & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    retained + u64::from(discarded > halfway || (discarded == halfway && retained & 1 != 0))
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    core::f32::consts::PI,
    f32_from_f64,
    f64::from,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::powf,
    libm::sinf,
    libm::cosf,
    libm::tanf
);
impl_float!(
    f64,
    u64,
    core::f64::consts::PI,
    f64_from_f64,
    f64_from_f64,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::pow,
    libm::sin,
    libm::cos,
    libm::tan
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::powf(2.0_f32, 10.0), 1024.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::tan(0.0_f64), 0.0));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
    }
}
