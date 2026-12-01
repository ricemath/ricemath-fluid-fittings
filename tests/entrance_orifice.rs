//! Independent data replay and limiting/scale properties of the orifice entrance.

use ricemath_fluid_fittings::entrance::{entrance_beveled_orifice, entrance_sharp};
use ricemath_fluid_fittings::{Error, Float};

fn replay<T: Float>(data: &str) {
    let mut counts = (0, 0);
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 9);
        assert_eq!(fields[0], "entrance_beveled_orifice");
        let args: Vec<_> = fields[1..5]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let result = entrance_beveled_orifice(args[0], args[1], args[2], args[3]);
        if fields[5] == "-" {
            let o: f64 = fields[6].parse().unwrap();
            let k: f64 = fields[7].parse().unwrap();
            let x: f64 = fields[8].parse().unwrap();
            let y = result.unwrap().to_f64();
            assert!(
                (y - o).abs() <= k * T::EPSILON.to_f64() * o.abs(),
                "{line}: {y}"
            );
            assert!((x - o).abs() <= 1e-9 * o.abs(), "{line}");
            counts.0 += 1;
        } else {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[5]));
            counts.1 += 1;
        }
    }
    assert_eq!(counts, (60, 6));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/entrance_orifice.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/entrance_orifice_f32.tsv"));
}

fn properties<T: Float>() {
    let c = T::from_f64;
    for b in [0.5_f64, 1.0] {
        let expected = 0.0696 * 1.622_f64.powi(2) + (1.622 - b * b).powi(2);
        for angle in [0, 15, 30, 45, 60, 90] {
            for t in [0.0, 0.02, 0.06, 0.2, 0.6] {
                let k =
                    entrance_beveled_orifice(c(1.0), c(b), c(t * b), c(f64::from(angle))).unwrap();
                if angle == 0 || angle == 90 || t == 0.0 {
                    assert!((k.to_f64() - expected).abs() <= 8.0 * T::EPSILON.to_f64() * expected);
                }
                let scaled = entrance_beveled_orifice(
                    c(2.0),
                    c(2.0 * b),
                    c(2.0 * t * b),
                    c(f64::from(angle)),
                )
                .unwrap();
                assert!((scaled - k).abs() <= c(4.0) * T::EPSILON * k.abs());
            }
        }
    }
    let k = entrance_beveled_orifice(c(1.0), c(1.0), c(0.2), c(0.0)).unwrap();
    assert!((k - entrance_sharp::<T>()).abs() <= c(1e-3) * entrance_sharp::<T>());
}

#[test]
fn limits_and_scale() {
    properties::<f64>();
    properties::<f32>();
}

fn invalid_inputs<T: Float>() {
    let c = T::from_f64;
    let valid = [c(1.0), c(0.5), c(0.1), c(45.0)];
    for (index, name) in ["d", "d_o", "l", "angle"].into_iter().enumerate() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            let mut args = valid;
            args[index] = c(bad);
            assert!(
                matches!(entrance_beveled_orifice(args[0], args[1], args[2], args[3]),
                Err(Error::InvalidInput { name: got, .. }) if got == name)
            );
        }
    }
    assert!(matches!(
        entrance_beveled_orifice(c(0.0), c(0.0), c(-1.0), c(-1.0)),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        entrance_beveled_orifice(c(0.0), c(0.5), c(-1.0), c(-1.0)),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        entrance_beveled_orifice(c(1.0), c(2.0), c(-1.0), c(-1.0)),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    assert!(matches!(
        entrance_beveled_orifice(c(1.0), c(0.5), c(-1.0), c(-1.0)),
        Err(Error::InvalidInput { name: "l", .. })
    ));
    assert!(entrance_beveled_orifice(c(1.0), c(0.5), c(-0.0), c(-0.0)).is_ok());
    assert!(matches!(
        entrance_beveled_orifice(c(1.0), c(1e-30), T::MAX, c(45.0)),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn invalid_and_overflow() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}
