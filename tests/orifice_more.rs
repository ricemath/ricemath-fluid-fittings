//! Quarter-circle orifice coefficient and coefficient from loss: generated O/X rows and
//! route P properties.

use ricemath_fluid_fittings::orifice::{
    orifice_coefficient_from_loss, orifice_loss_coefficient, orifice_quarter_circle_coefficient,
};
use ricemath_fluid_fittings::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0);
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let mut next = || T::from_f64(fields.next().unwrap().parse().unwrap());
        let [d, d_o, k] = core::array::from_fn(|_| next());
        let result = if name == "orifice_quarter_circle_coefficient" {
            orifice_quarter_circle_coefficient(d, d_o)
        } else {
            assert_eq!(name, "orifice_coefficient_from_loss");
            orifice_coefficient_from_loss(d, d_o, k)
        };
        let error = fields.next().unwrap();
        if error == "-" {
            let o: f64 = fields.next().unwrap().parse().unwrap();
            let bound: f64 = fields.next().unwrap().parse().unwrap();
            let y = result.unwrap().to_f64();
            assert!(
                (y - o).abs() <= bound * T::EPSILON.to_f64() * o.abs(),
                "{line}: {y}"
            );
            let x = fields.next().unwrap();
            if x != "-" {
                let x: f64 = x.parse().unwrap();
                assert!((x - o).abs() <= 1e-9 * o.abs(), "{line}");
            }
            counts.0 += 1;
        } else {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == error));
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (37, 6));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/orifice_more.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/orifice_more_f32.tsv"));
}

fn properties<T: Float>() {
    for b in [0.3, 0.6] {
        let d_o = T::from_f64(b);
        for c in [0.6, 0.75, 1.0] {
            let c = T::from_f64(c);
            let k = orifice_loss_coefficient(T::ONE, d_o, c).unwrap();
            let back = orifice_coefficient_from_loss(T::ONE, d_o, k).unwrap();
            assert!((back - c).abs() <= T::from_f64(32.0) * T::EPSILON * c.abs());
        }
        let mut last = T::from_f64(f64::MAX);
        for k in [0.01, 0.1, 1.0, 10.0, 100.0] {
            let c = orifice_coefficient_from_loss(T::ONE, d_o, T::from_f64(k)).unwrap();
            assert!(c < last);
            last = c;
        }
    }
}

#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn nonfinite_inputs_and_order() {
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        assert!(matches!(orifice_quarter_circle_coefficient(1.0, bad),
            Err(Error::InvalidInput { name, .. }) if name == "d_o"));
        assert!(matches!(orifice_coefficient_from_loss(1.0, 0.5, bad),
            Err(Error::InvalidInput { name, .. }) if name == "k"));
    }
}
