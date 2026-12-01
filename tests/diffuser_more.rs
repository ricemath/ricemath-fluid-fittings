//! Curved diffuser and pipe reducer: generated O/X rows and route P properties.

use ricemath_fluid_fittings::diffuser::{diffuser_curved, diffuser_pipe_reducer};
use ricemath_fluid_fittings::{Error, Float};

fn properties<T: Float>() {
    for b in [0.3, 0.6, 0.9, 1.0 - 2.0_f64.powi(-20)] {
        let d1 = T::from_f64(b);
        for t in [0.0, 0.25, 0.5, 1.0, 1.5, 2.0] {
            let l = T::from_f64(t) * d1;
            assert_eq!(diffuser_curved(T::ONE, T::ONE, l).unwrap(), T::ZERO);
            let k = diffuser_curved(d1, T::ONE, l).unwrap();
            let scaled = diffuser_curved(d1 * T::TWO, T::TWO, l * T::TWO).unwrap();
            assert!((k - scaled).abs() <= T::from_f64(4.0) * T::EPSILON * k.abs());
        }
        let k = |fd| diffuser_pipe_reducer(d1, T::ONE, T::ONE, fd, T::ZERO).unwrap();
        assert_eq!(k(T::ZERO), T::ZERO);
        assert!(k(T::from_f64(0.02)) > k(T::from_f64(0.01)));
    }
}

#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}
