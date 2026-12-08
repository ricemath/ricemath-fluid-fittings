//! Boundary regressions for the bit assembly of the `f32` narrowing.
//!
//! The three `|` operators of `f32_from_f64` join bit fields that do not overlap, so `^`
//! gives the same bits (see `docs/mutants/3-float-diffuser.md`). These tests pin the
//! observable result at the inputs that set every joined field at once: the sign bit, a
//! quiet NaN with payload bits, the largest finite value and the smallest subnormals.

use ricemath_fluid_fittings::Float;

/// Given an `f32` widened exactly to `f64`, when it is narrowed again, then the bits are
/// the same: widening is exact, so the nearest `f32` is the value itself. The widening is
/// the crate's own `to_f64`: a hardware cast drops the NaN payload on some targets.
fn assert_round_trip(bits: u32) {
    let value = f32::from_bits(bits);
    let narrowed = <f32 as Float>::from_f64(<f32 as Float>::to_f64(value));
    assert_eq!(narrowed.to_bits(), bits, "bits {bits:#010x}");
}

#[test]
fn given_quiet_nan_with_payload_when_narrowed_then_sign_and_payload_bits_survive() {
    // Quiet NaNs: quiet bit with the lowest, the highest and all payload bits, both signs.
    for bits in [
        0x7fc0_0000_u32,
        0x7fc0_0001,
        0x7fe0_0000,
        0x7fff_ffff,
        0xffc0_0000,
        0xffc0_0001,
        0xffff_ffff,
    ] {
        assert_round_trip(bits);
    }
}

#[test]
fn given_quiet_nan_with_payload_when_widened_then_sign_and_payload_bits_are_kept() {
    // Regression: a hardware widening returns the canonical NaN on RISC-V and the payload
    // bit 0x0000_0001 of 0x7fc0_0001 was lost before the narrowing.
    for (bits, sign) in [(0x7fc0_0001_u32, 0_u64), (0xffc0_0001, 1 << 63)] {
        let wide = <f32 as Float>::to_f64(f32::from_bits(bits)).to_bits();
        assert_eq!(wide & (1 << 63), sign, "bits {bits:#010x}");
        assert_eq!(wide & 0x7ff8_0000_0000_0000, 0x7ff8_0000_0000_0000);
        assert_eq!(wide & 0x0007_ffff_ffff_ffff, 1 << 29, "bits {bits:#010x}");
    }
}

#[test]
fn given_negative_boundaries_when_narrowed_then_sign_bit_and_magnitude_survive() {
    for bits in [
        0x8000_0000_u32, // -0
        0x8000_0001,     // smallest negative subnormal
        0x807f_ffff,     // largest negative subnormal
        0x8080_0000,     // smallest negative normal
        0xff7f_ffff,     // most negative finite
        0xff80_0000,     // negative infinity
        0x0000_0001,
        0x007f_ffff,
        0x7f7f_ffff,
        0x7f80_0000,
    ] {
        assert_round_trip(bits);
    }
}

#[test]
fn given_negative_subnormal_tie_when_narrowed_then_rounds_to_even_with_sign() {
    // Half of the smallest subnormal is exactly a tie between 0 and it: even is 0, so the
    // result is a signed zero. Three halves is a tie between 1 and 2 ulps: even is 2.
    let tiny = f64::from(f32::from_bits(1));
    for (sign, value) in [(0_u32, 1.0_f64), (0x8000_0000, -1.0)] {
        let half = <f32 as Float>::from_f64(value * tiny / 2.0);
        assert_eq!(half.to_bits(), sign);
        let three_halves = <f32 as Float>::from_f64(value * tiny * 1.5);
        assert_eq!(three_halves.to_bits(), sign | 2);
    }
}
