//! Regressions at the 6 places that `docs/mutants/6-float-diffuser.md` lists as equivalent mutants.
//!
//! The mutants cannot be killed (the operands share no bit, or both branches give the same
//! bits), so these tests pin what a user sees at those places: the bits of the `f32` and `f64`
//! conversions of `Float` at their field boundaries, and `diffuser_conical` at `d1 / d2 = 0.5`.
//! Expected bits come from the IEEE 754 binary32 and binary64 layouts, not from the code.

use ricemath_fluid_fittings::{Float, diffuser_conical};

/// Given an `f32` NaN of each sign with the smallest and the largest payload, when it is
/// widened with `to_f64`, then the sign is bit 63, the result is a quiet NaN and the 23
/// payload bits move to the top of the 52 fraction bits.
#[test]
fn given_f32_nan_when_widened_then_sign_and_payload_keep_their_bits() {
    let cases: [(u32, u64); 6] = [
        (0x7fc0_0000, 0x7ff8_0000_0000_0000),
        (0xffc0_0000, 0xfff8_0000_0000_0000),
        (0x7f80_0001, 0x7ff8_0000_2000_0000),
        (0xff80_0001, 0xfff8_0000_2000_0000),
        (0x7fff_ffff, 0x7fff_ffff_e000_0000),
        (0xffff_ffff, 0xffff_ffff_e000_0000),
    ];
    for (narrow, wide) in cases {
        let got = f32::from_bits(narrow).to_f64().to_bits();
        assert_eq!(got, wide, "f32 bits {narrow:#010x}: f64 bits {got:#018x}");
    }
}

/// Given `f64` values at the NaN, overflow and subnormal limits of `f32`, when they are
/// narrowed with `from_f64`, then the sign bit 31 and the magnitude bits join without change.
#[test]
fn given_f64_at_f32_limits_when_narrowed_then_bits_are_exact() {
    let max = f64::from(f32::MAX);
    let tiny = 2.0_f64.powi(-149);
    let cases: [(f64, u32); 12] = [
        (f64::from_bits(0x7ff0_0000_0000_0001), 0x7fc0_0000),
        (f64::from_bits(0xfff0_0000_0000_0001), 0xffc0_0000),
        (f64::from_bits(0xffff_ffff_ffff_ffff), 0xffff_ffff),
        (f64::INFINITY, 0x7f80_0000),
        (f64::NEG_INFINITY, 0xff80_0000),
        (max, 0x7f7f_ffff),
        (-max, 0xff7f_ffff),
        (f64::MAX, 0x7f80_0000),
        (-f64::MAX, 0xff80_0000),
        (tiny, 0x0000_0001),
        (-tiny, 0x8000_0001),
        (-tiny / 2.0, 0x8000_0000),
    ];
    for (wide, narrow) in cases {
        let got = f32::from_f64(wide).to_bits();
        assert_eq!(
            got,
            narrow,
            "f64 bits {:#018x}: f32 bits {got:#010x}",
            wide.to_bits()
        );
    }
}

/// Given `d1 / d2` exactly one half and one step below it, when `diffuser_conical` runs in
/// the 20-to-60-degree and the above-60-degree branches, then the result is finite, positive
/// and joins the value below the boundary without a step.
#[test]
fn given_half_ratio_when_diffuser_conical_runs_then_no_step_at_boundary() {
    let ratio_wide = f64::from_bits(0.5_f64.to_bits() - 1);
    let ratio_narrow = f32::from_bits(0.5_f32.to_bits() - 1);
    for angle in [25.0, 40.0, 60.0, 61.0, 120.0, 180.0] {
        let wide_half = diffuser_conical(0.5_f64, 1.0, angle, 0.02).unwrap();
        let wide_below = diffuser_conical(ratio_wide, 1.0, angle, 0.02).unwrap();
        assert!(
            wide_half.is_finite() && wide_half > 0.0,
            "angle {angle}: k = {wide_half}"
        );
        assert!(
            (wide_half - wide_below).abs() <= 1e-12 * wide_half,
            "angle {angle}: {wide_half} vs {wide_below}"
        );

        let cone = f32::from_f64(angle);
        let narrow_half = diffuser_conical(0.5_f32, 1.0, cone, 0.02).unwrap().to_f64();
        let narrow_below = diffuser_conical(ratio_narrow, 1.0, cone, 0.02)
            .unwrap()
            .to_f64();
        assert!(
            narrow_half.is_finite() && narrow_half > 0.0,
            "angle {angle}: k = {narrow_half}"
        );
        assert!(
            (narrow_half - narrow_below).abs() <= 1e-4 * narrow_half,
            "angle {angle}: {narrow_half} vs {narrow_below}"
        );
        assert!(
            (narrow_half - wide_half).abs() <= 1e-4 * wide_half,
            "angle {angle}: {narrow_half} vs {wide_half}"
        );
    }
}
