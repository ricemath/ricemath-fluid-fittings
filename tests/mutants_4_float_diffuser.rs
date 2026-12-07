//! Boundary regressions for the `b < 0.5` branch tests of `diffuser_conical`.
//!
//! At `b = 0.5` exactly both branches give the same bits, so `<` and `<=` cannot be told
//! apart (see `docs/mutants/4-float-diffuser.md`). These tests pin the observable result
//! at the boundary: it is finite, positive and joins the value just below the boundary
//! without a step, for the 20-to-60-degree and the above-60-degree branches.

use ricemath_fluid_fittings::{Float, diffuser_conical};

/// Given `d1 / d2` exactly at one half and one step below it, when `diffuser_conical`
/// runs at `angle`, then the two results agree to a few rounding steps.
fn assert_no_step_at_half<T: Float + core::fmt::Debug>(angle: f64, below: T, tol: f64) {
    let one = T::from_f64(1.0);
    let half = T::from_f64(0.5);
    let a = T::from_f64(angle);
    let fd = T::from_f64(0.02);
    let at = diffuser_conical(half, one, a, fd).unwrap().to_f64();
    let near = diffuser_conical(below, one, a, fd).unwrap().to_f64();
    assert!(at.is_finite() && at > 0.0, "angle {angle}: k = {at}");
    assert!(
        (at - near).abs() <= tol * at,
        "angle {angle}: k(0.5) = {at}, k(below) = {near}"
    );
}

#[test]
fn given_half_ratio_f64_when_angle_crosses_branches_then_no_step_at_boundary() {
    let below = f64::from_bits(0.5_f64.to_bits() - 1);
    for angle in [20.5, 30.0, 45.0, 60.0, 60.5, 90.0, 135.0, 180.0] {
        assert_no_step_at_half::<f64>(angle, below, 1e-12);
    }
}

#[test]
fn given_half_ratio_f32_when_angle_crosses_branches_then_no_step_at_boundary() {
    let below = f32::from_bits(0.5_f32.to_bits() - 1);
    for angle in [20.5, 30.0, 45.0, 60.0, 60.5, 90.0, 135.0, 180.0] {
        assert_no_step_at_half::<f32>(angle, below, 1e-4);
    }
}
