//! Tests of the `_u` forms of `orifice` and `flow`: slopes, bits, seams, limits, Monte Carlo.
use ff::meter::{Meter, Taps};
use ff::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_fluid_fittings as ff;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).expect("valid std_dev")
}

/// Central finite difference of a plain function (check only; the library uses exact derivatives).
fn fd(f: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-6 * x.abs();
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// Compares a gradient with finite differences of the plain function of an array.
fn check_gradient<const N: usize>(
    name: &str,
    x: [f64; N],
    plain: &dyn Fn([f64; N]) -> f64,
    gradient: [f64; N],
) {
    for (i, g) in gradient.iter().enumerate() {
        let want = fd(
            &|v| {
                let mut y = x;
                if let Some(c) = y.get_mut(i) {
                    *c = v;
                }
                plain(y)
            },
            x.get(i).copied().unwrap_or(1.0),
        );
        assert!(
            (g - want).abs() <= 2e-5 * want.abs().max(g.abs()).max(1e-12),
            "{name} input {i}: {g} against {want}"
        );
    }
}

/// A fixed-seed generator of normal numbers.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let hi = u32::try_from(self.0 >> 32).unwrap_or(u32::MAX);
        (f64::from(hi) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// The `std_dev` of a plain function over `n` normal samples; `link` correlates inputs 0 and 1.
fn monte_carlo<const N: usize>(
    x: [f64; N],
    u: [f64; N],
    link: f64,
    plain: &dyn Fn([f64; N]) -> Option<f64>,
) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 100_000;
    let (mut sum, mut sq, mut count) = (0.0, 0.0, 0.0);
    for _ in 0..n {
        let mut y = x;
        let mut z = [0.0; N];
        for c in &mut z {
            *c = rng.normal();
        }
        if let (Some(z1), Some(z0)) = (z.get(1).copied(), z.first().copied()) {
            if let Some(c) = z.get_mut(1) {
                *c = link * z0 + (1.0 - link * link).sqrt() * z1;
            }
        }
        for ((yv, zv), uv) in y.iter_mut().zip(&z).zip(&u) {
            *yv += zv * uv;
        }
        if let Some(v) = plain(y) {
            sum += v;
            sq += v * v;
            count += 1.0;
        }
    }
    let mean = sum / count;
    (sq / count - mean * mean).sqrt()
}

const TAPS: [Taps; 3] = [Taps::Corner, Taps::DAndHalfD, Taps::Flange];

#[test]
fn given_any_point_when_u_runs_then_value_bits_equal_plain_and_exact_gives_zero() {
    let e = Measured::exact;
    for taps in TAPS {
        let r = ff::orifice::orifice_coefficient_u(e(0.1_f64), e(0.05), e(1.0e5), taps).unwrap();
        let want = ff::orifice_coefficient(0.1_f64, 0.05, 1.0e5, taps).unwrap();
        assert_eq!(r.value.to_bits(), want.to_bits());
        assert_eq!(r.std_dev, 0.0);
        let meter = Meter::Orifice(taps);
        let r = ff::flow::mass_flow_u(
            meter,
            e(0.1_f64),
            e(0.05),
            e(1.0e4),
            e(998.0),
            e(1e-3),
            e(0.99),
        )
        .unwrap();
        let want = ff::mass_flow(meter, 0.1_f64, 0.05, 1.0e4, 998.0, 1e-3, 0.99).unwrap();
        assert_eq!(r.value.to_bits(), want.to_bits());
        assert_eq!(r.std_dev, 0.0);
    }
    let x = Measured::<f32>::exact;
    let r =
        ff::orifice::orifice_expansibility_u(x(0.1), x(0.05), x(2.0e5), x(1.8e5), x(1.4)).unwrap();
    let want = ff::orifice_expansibility(0.1_f32, 0.05, 2.0e5, 1.8e5, 1.4).unwrap();
    assert_eq!(r.value.to_bits(), want.to_bits());
    assert_eq!(r.std_dev, 0.0);
    let r = ff::flow::differential_pressure_u(
        Meter::VenturiNozzle,
        e(0.1_f64),
        e(0.05),
        e(5.0),
        e(998.0),
        e(1e-3),
        e(0.99),
    )
    .unwrap();
    let want =
        ff::differential_pressure(Meter::VenturiNozzle, 0.1_f64, 0.05, 5.0, 998.0, 1e-3, 0.99)
            .unwrap();
    assert_eq!(r.value.to_bits(), want.to_bits());
}

#[test]
fn given_orifice_functions_when_propagated_then_gradients_match_finite_differences() {
    for taps in TAPS {
        for d in [0.05_f64, 0.1] {
            let x = [d, d / 2.0, 1.0e5];
            let p = ff::orifice::orifice_coefficient_propagate(x, [0.0; 3], taps, None).unwrap();
            check_gradient(
                "orifice_coefficient",
                x,
                &|v| ff::orifice_coefficient(v[0], v[1], v[2], taps).unwrap(),
                p.gradient,
            );
        }
    }
    let x = [0.1, 0.05, 2.0e5, 1.8e5, 1.4];
    let p = ff::orifice::orifice_expansibility_propagate(x, [0.0; 5], None).unwrap();
    check_gradient(
        "orifice_expansibility",
        x,
        &|v| ff::orifice_expansibility(v[0], v[1], v[2], v[3], v[4]).unwrap(),
        p.gradient,
    );
    let x = [0.1, 0.05, 0.6, 5.0e3];
    let p = ff::orifice::orifice_pressure_loss_propagate(x, [0.0; 4], None).unwrap();
    check_gradient(
        "orifice_pressure_loss",
        x,
        &|v| ff::orifice_pressure_loss(v[0], v[1], v[2], v[3]).unwrap(),
        p.gradient,
    );
    let x = [0.1, 0.05, 0.6];
    let p = ff::orifice::orifice_loss_coefficient_propagate(x, [0.0; 3], None).unwrap();
    check_gradient(
        "orifice_loss_coefficient",
        x,
        &|v| ff::orifice_loss_coefficient(v[0], v[1], v[2]).unwrap(),
        p.gradient,
    );
    let x = [0.1, 0.05];
    let p = ff::orifice::orifice_quarter_circle_coefficient_propagate(x, [0.0; 2], None).unwrap();
    check_gradient(
        "orifice_quarter_circle_coefficient",
        x,
        &|v| ff::orifice_quarter_circle_coefficient(v[0], v[1]).unwrap(),
        p.gradient,
    );
    let x = [0.1, 0.05, 10.0];
    let p = ff::orifice::orifice_coefficient_from_loss_propagate(x, [0.0; 3], None).unwrap();
    check_gradient(
        "orifice_coefficient_from_loss",
        x,
        &|v| ff::orifice_coefficient_from_loss(v[0], v[1], v[2]).unwrap(),
        p.gradient,
    );
}

#[test]
fn given_every_meter_when_propagated_then_flow_gradients_match_finite_differences() {
    let meters = [
        Meter::Orifice(Taps::Corner),
        Meter::Orifice(Taps::DAndHalfD),
        Meter::Orifice(Taps::Flange),
        Meter::Isa1932Nozzle,
        Meter::LongRadiusNozzle,
        Meter::VenturiNozzle,
    ];
    for meter in meters {
        for d in [0.05_f64, 0.1] {
            let x = [d, d / 2.0, 1.0e4, 998.0, 1.0e-3, 0.99];
            let p = ff::flow::mass_flow_propagate(meter, x, [0.0; 6], None).unwrap();
            check_gradient(
                "mass_flow",
                x,
                &|v| ff::mass_flow(meter, v[0], v[1], v[2], v[3], v[4], v[5]).unwrap(),
                p.gradient,
            );
            let x = [d, d / 2.0, 5.0, 998.0, 1.0e-3, 0.99];
            let p = ff::flow::differential_pressure_propagate(meter, x, [0.0; 6], None).unwrap();
            check_gradient(
                "differential_pressure",
                x,
                &|v| ff::differential_pressure(meter, v[0], v[1], v[2], v[3], v[4], v[5]).unwrap(),
                p.gradient,
            );
        }
    }
}

#[test]
fn given_d_near_the_seam_when_u_runs_then_corner_warns_and_std_dev_covers_monte_carlo() {
    let x = [0.07112, 0.035, 1.0e5];
    let u = [1.0e-3, 1.0e-4, 2.0e3];
    for taps in TAPS {
        let r =
            ff::orifice::orifice_coefficient_u(m(x[0], u[0]), m(x[1], u[1]), m(x[2], u[2]), taps)
                .unwrap();
        let w = r.warning.expect("near_limit at the seam");
        assert_eq!(w.kind, WarningKind::NearLimit);
        assert_eq!(w.input, "d");
        let mc = monte_carlo(x, u, 0.0, &|v| {
            ff::orifice_coefficient(v[0], v[1], v[2], taps).ok()
        });
        assert!(r.std_dev >= 0.99 * mc, "{} against {mc}", r.std_dev);
    }
    // Far from the seam there is no warning.
    let r = ff::orifice::orifice_coefficient_u(
        m(0.2, 1.0e-3),
        m(0.1, 1.0e-4),
        m(1.0e5, 2.0e3),
        Taps::Corner,
    )
    .unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn given_five_functions_when_monte_carlo_runs_then_std_dev_is_not_less_than_99_percent() {
    // Orifice pressure loss with linked d and d_o.
    let x = [0.1, 0.05, 0.6, 5.0e3];
    let u = [1.0e-3, 5.0e-4, 6.0e-3, 50.0];
    let r = ff::orifice::orifice_pressure_loss_propagate(
        x,
        u,
        Some(&[
            [1.0, 0.8, 0.0, 0.0],
            [0.8, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]),
    )
    .unwrap();
    let mc = monte_carlo(x, u, 0.8, &|v| {
        ff::orifice_pressure_loss(v[0], v[1], v[2], v[3]).ok()
    });
    assert!(
        r.output.std_dev >= 0.99 * mc && r.output.std_dev <= 1.02 * mc,
        "{} against {mc}",
        r.output.std_dev
    );
    // Orifice expansibility.
    let x = [0.1, 0.05, 2.0e5, 1.8e5, 1.4];
    let u = [5.0e-4, 5.0e-4, 1.0e3, 1.0e3, 0.01];
    let r = ff::orifice::orifice_expansibility_propagate(x, u, None).unwrap();
    let mc = monte_carlo(x, u, 0.0, &|v| {
        ff::orifice_expansibility(v[0], v[1], v[2], v[3], v[4]).ok()
    });
    assert!(r.output.std_dev >= 0.99 * mc && r.output.std_dev <= 1.02 * mc);
    // Mass flow and differential pressure of an orifice, d at the seam.
    let meter = Meter::Orifice(Taps::Flange);
    let x = [0.07112, 0.035, 1.0e4, 998.0, 1.0e-3, 0.99];
    let u = [5.0e-4, 2.0e-4, 100.0, 1.0, 1.0e-5, 1.0e-3];
    let r = ff::flow::mass_flow_propagate(meter, x, u, None).unwrap();
    assert_eq!(r.output.warning.map(|w| w.input), Some("d"));
    let mc = monte_carlo(x, u, 0.0, &|v| {
        ff::mass_flow(meter, v[0], v[1], v[2], v[3], v[4], v[5]).ok()
    });
    assert!(
        r.output.std_dev >= 0.99 * mc,
        "{} against {mc}",
        r.output.std_dev
    );
    let x = [0.1, 0.05, 5.0, 998.0, 1.0e-3, 0.99];
    let u = [5.0e-4, 2.0e-4, 0.05, 1.0, 1.0e-5, 1.0e-3];
    let r = ff::flow::differential_pressure_propagate(Meter::Isa1932Nozzle, x, u, None).unwrap();
    let mc = monte_carlo(x, u, 0.0, &|v| {
        ff::differential_pressure(Meter::Isa1932Nozzle, v[0], v[1], v[2], v[3], v[4], v[5]).ok()
    });
    assert!(r.output.std_dev >= 0.99 * mc && r.output.std_dev <= 1.02 * mc);
}

#[test]
fn given_inputs_near_a_range_limit_when_u_runs_then_near_limit_names_the_input() {
    let r = ff::orifice::orifice_pressure_loss_u(
        m(0.1, 0.0),
        m(0.05, 0.0),
        m(0.6, 0.0),
        m(100.0, 60.0),
    )
    .unwrap();
    assert_eq!(
        r.warning.map(|w| (w.kind, w.input)),
        Some((WarningKind::NearLimit, "dp"))
    );
    let r = ff::orifice::orifice_coefficient_from_loss_u(m(0.1, 0.0), m(0.05, 0.0), m(1.0, 0.6))
        .unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("k"));
    let r = ff::flow::mass_flow_u(
        Meter::VenturiNozzle,
        m(0.1, 0.0),
        m(0.05, 0.0),
        m(1.0e4, 0.0),
        m(998.0, 0.0),
        m(1.0e-3, 0.0),
        m(0.99, 0.006),
    )
    .unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("epsilon"));
}

#[test]
fn given_bad_std_dev_or_correlation_when_propagated_then_error_names_the_cause() {
    let bad =
        ff::orifice::orifice_loss_coefficient_propagate([0.1, 0.05, 0.6], [0.0, -1.0, 0.0], None);
    assert!(matches!(
        bad,
        Err(UncertainError::BadStdDev { input: "d_o" })
    ));
    let skew = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let bad =
        ff::orifice::orifice_loss_coefficient_propagate([0.1, 0.05, 0.6], [0.0; 3], Some(&skew));
    assert!(matches!(bad, Err(UncertainError::BadCorrelation { .. })));
    let plain = ff::orifice::orifice_quarter_circle_coefficient_u(m(0.1, 0.0), m(0.2, 0.0));
    assert!(plain.is_err());
}
