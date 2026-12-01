//! Curved diffuser and pipe reducer: generated O/X rows and route P properties.

use ricemath_fluid_fittings::diffuser::{diffuser_curved, diffuser_pipe_reducer};
use ricemath_fluid_fittings::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0);
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        let mut next = || T::from_f64(fields.next().unwrap().parse().unwrap());
        let [d1, d2, l, fd1, fd2] = core::array::from_fn(|_| next());
        let result = match name {
            "diffuser_curved" => diffuser_curved(d1, d2, l),
            "diffuser_pipe_reducer" => diffuser_pipe_reducer(d1, d2, l, fd1, fd2),
            _ => unreachable!("unknown function {name}"),
        };
        let error = fields.next().unwrap();
        if error == "-" {
            let o: f64 = fields.next().unwrap().parse().unwrap();
            let k: f64 = fields.next().unwrap().parse().unwrap();
            let y = result.unwrap().to_f64();
            assert!(
                (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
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
    assert_eq!(counts, (36, 8));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/diffuser_more.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/diffuser_more_f32.tsv"));
}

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

#[test]
fn nonfinite_inputs_order_and_overflow() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        for (a, expected) in [
            ([bad, bad, bad, bad, bad], "d1"),
            ([0.5, bad, bad, bad, bad], "d2"),
            ([0.5, 1.0, bad, bad, bad], "l"),
            ([0.5, 1.0, 1.0, bad, bad], "fd1"),
            ([0.5, 1.0, 1.0, 0.0, bad], "fd2"),
        ] {
            let [d1, d2, l, fd1, fd2] = a;
            assert!(matches!(diffuser_pipe_reducer(d1, d2, l, fd1, fd2),
                Err(Error::InvalidInput { name, .. }) if name == expected));
            if ["d1", "d2", "l"].contains(&expected) {
                assert!(matches!(diffuser_curved(d1, d2, l),
                    Err(Error::InvalidInput { name, .. }) if name == expected));
            }
        }
    }
    assert!(matches!(
        diffuser_curved(0.5, 1.0, f64::MAX),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        diffuser_pipe_reducer(0.5, 1.0, f64::MAX, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
