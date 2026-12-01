use ricemath_fluid_fittings::entrance::{entrance_beveled_orifice, entrance_sharp};

#[test]
fn zero_length_limit() {
    let k = entrance_beveled_orifice(1.0_f64, 0.5, 0.0, 45.0).unwrap();
    let expected = 0.0696 * 1.622_f64.powi(2) + (1.622_f64 - 0.25).powi(2);
    assert!((k - expected).abs() <= 8.0 * f64::EPSILON * expected);
    assert!((entrance_beveled_orifice(1.0, 1.0, 0.0, 0.0).unwrap()
        - entrance_sharp::<f64>()).abs() <= 1e-3 * entrance_sharp::<f64>());
}
