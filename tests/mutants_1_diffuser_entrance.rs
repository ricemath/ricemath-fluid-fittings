//! Regression tests for observable diffuser and entrance mutations.

use ricemath_fluid_fittings::diffuser::diffuser_pipe_reducer;
use ricemath_fluid_fittings::{Float, Taps, entrance_distance, orifice_coefficient};

fn reducer_scale<T: Float>(fd1: T, fd2: T) {
    // Given one geometry in two length units, changing units must preserve K.
    let original = diffuser_pipe_reducer(T::from_f64(0.5), T::ONE, T::ONE, fd1, fd2).unwrap();
    let scaled = diffuser_pipe_reducer(T::ONE, T::TWO, T::TWO, fd1, fd2).unwrap();
    assert_eq!(original, scaled);
}

#[test]
fn reducer_upstream_friction_is_independent_of_length_units() {
    // Isolate the wall term with the downstream friction factor set to zero.
    reducer_scale::<f64>(0.02, 0.0);
    reducer_scale::<f32>(0.02, 0.0);
}

#[test]
fn reducer_downstream_friction_is_independent_of_length_units() {
    // Isolate the downstream term with the upstream friction factor set to zero.
    reducer_scale::<f64>(0.0, 0.02);
    reducer_scale::<f32>(0.0, 0.02);
}

#[test]
fn entrance_at_gap_limit_retains_polynomial_rounding() {
    // Given the exact branch limit, the polynomial rounds one ulp above 0.57.
    // Immediately above it, the constant branch returns the literal 0.57.
    let limit = 0.05_f64;
    let above = f64::from_bits(limit.to_bits() + 1);
    let at = entrance_distance(1.0, limit).unwrap();
    let after = entrance_distance(1.0, above).unwrap();
    assert_eq!(after.to_bits(), 0.57_f64.to_bits());
    assert_eq!(at.to_bits(), after.to_bits() + 1);
}

#[test]
fn orifice_at_diameter_limit_skips_small_pipe_correction() {
    // These binary32 inputs make the final tap subtraction cancel exactly.
    // At the diameter limit, no small-pipe term may perturb that exact zero.
    // The correlation's validity ranges are deliberately not domain checks.
    let diameter = 0.07112_f32;
    let coefficient =
        orifice_coefficient(diameter, diameter * 0.999, 356.993_62, Taps::Flange).unwrap();
    assert_eq!(coefficient.to_bits(), 0.0_f32.to_bits());
}
