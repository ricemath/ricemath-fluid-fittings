//! Boundary regressions for the two equivalent conical-diffuser comparisons.

mod common;

use core::cell::Cell;

use ricemath_fluid_fittings::{Float, diffuser_conical};

fn half_ratio_boundaries<T: Float>() {
    let middle = Cell::new(0);
    let wide = Cell::new(0);
    // Replay supplies independent oracle and fluids values, including beta = 0.5.
    let report = common::replay::<T, _>("diffuser_conical", |args| {
        let result = diffuser_conical(args[0], args[1], args[2], args[3]);
        let Ok(expected) = result else {
            return result;
        };
        let half_ratio = (args[0] / args[1]).to_f64().to_bits() == 0.5_f64.to_bits();
        if half_ratio && args[2] > T::from_f64(20.0) {
            if args[2] <= T::from_f64(60.0) {
                middle.set(middle.get() + 1);
            } else {
                wide.set(wide.get() + 1);
            }
            let expected = expected.to_f64().to_bits();
            // Given the exact half ratio, when length units change even to
            // subnormal or very large diameters, then K keeps the same bits.
            // This follows from dimensionless K, without repeating its formula.
            for large in [T::ONE / T::MAX, T::ONE, T::MAX] {
                let actual = diffuser_conical(large * T::HALF, large, args[2], args[3]);
                assert_eq!(
                    actual.unwrap().to_f64().to_bits(),
                    expected,
                    "angle={} fd={} d2={large}",
                    args[2],
                    args[3]
                );
            }
        }
        result
    });
    assert!(report.counts().0 > 0);
    // Prevent missing boundary fixtures from silently removing either check.
    assert!(middle.get() > 0);
    assert!(wide.get() > 0);
}

#[test]
fn given_half_ratio_f64_when_rescaled_then_boundary_bits_and_fixtures_agree() {
    half_ratio_boundaries::<f64>();
}

#[test]
fn given_half_ratio_f32_when_rescaled_then_boundary_bits_and_fixtures_agree() {
    half_ratio_boundaries::<f32>();
}
