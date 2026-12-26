//! The shared measured-value type of `ricemath-core` goes into a `_u` function with no conversion.
use num_core::Fraction;
use num_core::measured::Measured as Shared;
use ricemath_fluid_fittings::entrance::entrance_rounded_u;
use ricemath_fluid_fittings::uncertain::{Measured, UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let d: Shared<f64> = Shared::new(0.1, 0.0001).unwrap();
    let rc: Shared<f64> = Shared::new(1e-6, 1e-6).unwrap();
    let r = entrance_rounded_u(d, rc).unwrap();
    let again = entrance_rounded_u(
        Measured::new(0.1_f64, 0.0001).unwrap(),
        Measured::new(1e-6, 1e-6).unwrap(),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), again.value.to_bits());
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap()).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
    let r = entrance_rounded_u(
        Measured::from_fraction(Fraction::new(1, 10).unwrap()).unwrap(),
        Measured::exact(0.01_f64),
    )
    .unwrap();
    assert!(r.value.is_finite());
}

#[test]
fn shared_error_text_is_the_same() {
    let e: UncertainError = Shared::new(1.0_f64, -1.0)
        .map(|_| ())
        .map_err(UncertainError::from)
        .unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
