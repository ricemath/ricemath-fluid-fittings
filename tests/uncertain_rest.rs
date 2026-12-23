//! Tests of the `_u` and `_propagate` forms of `contraction`, `diffuser` and `entrance`:
//! value bits, exact inputs, near-limit warnings, seams (corner and jump), no-slope points and a
//! fixed-seed Monte Carlo comparison (also with linked inputs).

use ricemath_fluid_fittings::Error;
use ricemath_fluid_fittings::contraction::*;
use ricemath_fluid_fittings::diffuser::*;
use ricemath_fluid_fittings::entrance::*;
use ricemath_fluid_fittings::uncertain::{Measured, Uncertain, UncertainError};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn e(v: f64) -> Measured<f64> {
    Measured::exact(v)
}

/// A fixed-seed generator of normal numbers (xorshift64* and Box-Muller).
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let r = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (f64::from(u32::try_from(r >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Lower Cholesky factor of a correlation matrix.
fn cholesky(r: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = r.len();
    let mut l = vec![vec![0.0; n]; n];
    for j in 0..n {
        let d = r[j][j] - (0..j).map(|k| l[j][k] * l[j][k]).sum::<f64>();
        l[j][j] = d.sqrt();
        for i in j + 1..n {
            let s = r[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            l[i][j] = s / l[j][j];
        }
    }
    l
}

/// The standard deviation of the plain function over 40000 fixed-seed samples.
fn monte_carlo(
    f: &dyn Fn(&[f64]) -> Result<f64, Error>,
    x: &[f64],
    u: &[f64],
    corr: &[Vec<f64>],
) -> f64 {
    let l = cholesky(corr);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 40_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = x.iter().map(|_| rng.normal()).collect();
        let p: Vec<f64> = (0..x.len())
            .map(|i| x[i] + u[i] * (0..=i).map(|k| l[i][k] * z[k]).sum::<f64>())
            .collect();
        let v = f(&p).unwrap();
        s += v;
        s2 += v * v;
    }
    let mean = s / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

fn identity(n: usize) -> Vec<Vec<f64>> {
    (0..n)
        .map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect())
        .collect()
}

fn unavailable<T: core::fmt::Debug>(r: &Result<T, UncertainError>) {
    assert!(
        matches!(r, Err(UncertainError::Unavailable(_))),
        "expected unavailable, got {r:?}"
    );
}

fn warned(r: &Uncertain<f64>, input: &str) {
    let w = r.warning.expect("a near_limit warning");
    assert_eq!(w.input, input);
    assert_eq!(w.to_string(), format!("near_limit: {input}"));
}

macro_rules! bits {
    ($test:ident, $u:ident, $plain:ident, $($v:expr),+) => {
        #[test]
        fn $test() {
            let r = $u($(e($v)),+).unwrap();
            assert_eq!(r.value.to_bits(), $plain::<f64>($($v),+).unwrap().to_bits());
            assert_eq!(r.std_dev, 0.0);
            assert!(r.warning.is_none());
            let r = $u($(m($v, 1e-6 * $v)),+).unwrap();
            assert_eq!(r.value.to_bits(), $plain::<f64>($($v),+).unwrap().to_bits());
            assert!(r.std_dev > 0.0);
        }
    };
}

bits!(
    given_point_0_when_contraction_sudden_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    contraction_sudden_u,
    contraction_sudden,
    0.1,
    0.05
);
bits!(
    given_point_1_when_contraction_rounded_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    contraction_rounded_u,
    contraction_rounded,
    0.1,
    0.05,
    0.01
);
bits!(
    given_point_2_when_diffuser_conical_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    diffuser_conical_u,
    diffuser_conical,
    0.05,
    0.1,
    40.0,
    0.02
);
bits!(
    given_point_3_when_diffuser_conical_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    diffuser_conical_u,
    diffuser_conical,
    0.05,
    0.1,
    10.0,
    0.02
);
bits!(
    given_point_4_when_diffuser_conical_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    diffuser_conical_u,
    diffuser_conical,
    0.05,
    0.1,
    90.0,
    0.02
);
bits!(
    given_point_5_when_diffuser_curved_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    diffuser_curved_u,
    diffuser_curved,
    0.05,
    0.1,
    0.1
);
bits!(
    given_point_6_when_entrance_rounded_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    entrance_rounded_u,
    entrance_rounded,
    0.1,
    0.02
);
bits!(
    given_point_7_when_entrance_angled_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    entrance_angled_u,
    entrance_angled,
    45.0
);
bits!(
    given_point_8_when_entrance_beveled_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    entrance_beveled_u,
    entrance_beveled,
    0.1,
    0.02,
    45.0
);
bits!(
    given_point_9_when_entrance_distance_u_runs_then_value_bits_equal_plain_and_exact_gives_zero,
    entrance_distance_u,
    entrance_distance,
    0.1,
    0.002
);

#[test]
fn given_f32_inputs_when_u_runs_then_value_bits_equal_plain_f32() {
    let r = contraction_sudden_u(
        Measured::new(0.1_f32, 0.001).unwrap(),
        Measured::new(0.05_f32, 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        contraction_sudden(0.1_f32, 0.05).unwrap().to_bits()
    );
    assert!(r.std_dev > 0.0);
    let r = entrance_angled_u(Measured::new(45.0_f32, 1.0).unwrap()).unwrap();
    assert_eq!(
        r.value.to_bits(),
        entrance_angled(45.0_f32).unwrap().to_bits()
    );
}

#[test]
fn given_a_bad_std_dev_or_input_when_u_runs_then_the_error_names_it() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let r = contraction_sudden_u(e(0.05), e(0.1));
    assert!(matches!(
        r,
        Err(UncertainError::Plain(Error::InvalidInput {
            name: "d2",
            ..
        }))
    ));
    let r = entrance_angled_u(e(100.0));
    assert!(matches!(
        r,
        Err(UncertainError::Plain(Error::InvalidInput {
            name: "angle",
            ..
        }))
    ));
    let r = diffuser_curved_propagate([0.05, 0.1, 0.1], [0.0, f64::NAN, 0.0], None);
    assert!(matches!(r, Err(UncertainError::BadStdDev { input: "d2" })));
}

#[test]
fn given_a_nominal_near_a_range_edge_when_u_runs_then_near_limit_names_the_input() {
    let r = entrance_angled_u(m(89.9, 0.1)).unwrap();
    warned(&r, "angle");
    let r = entrance_distance_u(m(0.1, 0.001), m(0.001, 0.001)).unwrap();
    warned(&r, "t");
    let r = contraction_sudden_u(m(0.1, 0.0001), m(0.0999, 0.0001)).unwrap();
    assert!(r.warning.is_some());
    // The square root of rc: a nominal point inside the range near 0 gives the normal result.
    let r = entrance_rounded_u(m(0.1, 0.0001), m(1e-6, 1e-6)).unwrap();
    warned(&r, "rc");
    assert!(r.std_dev.is_finite());
    let r = diffuser_curved_u(m(0.05, 0.001), m(0.1, 0.001), m(0.001, 0.001)).unwrap();
    warned(&r, "l");
    let r = contraction_conical_u(m(0.1, 0.001), m(0.05, 0.001), m(179.5, 0.5), m(0.02, 0.001))
        .unwrap();
    warned(&r, "angle");
    let r = entrance_beveled_orifice_u(m(0.1, 0.001), m(0.0999, 0.001), e(0.02), e(45.0)).unwrap();
    assert!(r.warning.is_some());
    let r = diffuser_pipe_reducer_u(
        m(0.05, 0.001),
        m(0.1, 0.001),
        m(0.2, 0.005),
        m(0.002, 0.002),
        e(0.02),
    )
    .unwrap();
    warned(&r, "fd1");
    let r = entrance_beveled_u(m(0.1, 0.001), m(0.02, 0.001), m(89.9, 0.1)).unwrap();
    warned(&r, "angle");
    let r = contraction_rounded_u(m(0.1, 0.001), m(0.05, 0.001), m(0.04999, 0.001)).unwrap();
    assert!(r.warning.is_some());
}

#[test]
fn given_a_corner_when_u_runs_then_std_dev_is_at_least_0_99_of_monte_carlo() {
    // E2: entrance_distance at t/d = 0.05, from both sides.
    for t in [0.00499, 0.0050, 0.00501] {
        let r = entrance_distance_u(e(0.1), m(t, 0.00001)).unwrap();
        warned(&r, "t");
        let mc = monte_carlo(
            &|p| entrance_distance(p[0], p[1]),
            &[0.1, t],
            &[0.0, 0.00001],
            &identity(2),
        );
        assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
    }
    // E1: entrance_rounded at rc/d = 1, from both sides, one input and two inputs.
    for rc in [0.099, 0.1, 0.101] {
        let r = entrance_rounded_u(e(0.1), m(rc, 0.002)).unwrap();
        warned(&r, "rc");
        let mc = monte_carlo(
            &|p| entrance_rounded(p[0], p[1]),
            &[0.1, rc],
            &[0.0, 0.002],
            &identity(2),
        );
        assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
        let r = entrance_rounded_u(m(0.1, 0.001), m(rc, 0.002)).unwrap();
        let mc = monte_carlo(
            &|p| entrance_rounded(p[0], p[1]),
            &[0.1, rc],
            &[0.001, 0.002],
            &identity(2),
        );
        assert!(r.std_dev >= 0.99 * mc, "{} < {mc}", r.std_dev);
    }
}

#[test]
fn given_linked_inputs_at_a_corner_when_u_runs_then_std_dev_is_at_least_0_99_of_monte_carlo() {
    // D5: diffuser_conical at beta = 0.5, d1 and d2 linked.
    let corr = [
        [1.0, 0.8, 0.0, 0.0],
        [0.8, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let u = [0.001, 0.002, 0.0, 0.0];
    for d1 in [0.0498, 0.05, 0.0503] {
        let p = diffuser_conical_propagate([d1, 0.1, 40.0, 0.02], u, Some(&corr)).unwrap();
        assert!(p.output.warning.is_some());
        let rows: Vec<Vec<f64>> = corr.iter().map(|r| r.to_vec()).collect();
        let mc = monte_carlo(
            &|q| diffuser_conical(q[0], q[1], q[2], q[3]),
            &[d1, 0.1, 40.0, 0.02],
            &u,
            &rows,
        );
        assert!(p.output.std_dev >= 0.99 * mc, "{} < {mc}", p.output.std_dev);
    }
    // D6: the same at 90 degrees, with an uncertain angle.
    let u = [0.001, 0.002, 1.0, 0.0];
    let p = diffuser_conical_propagate([0.05, 0.1, 90.0, 0.02], u, Some(&corr)).unwrap();
    assert!(p.output.warning.is_some());
    let rows: Vec<Vec<f64>> = corr.iter().map(|r| r.to_vec()).collect();
    let mc = monte_carlo(
        &|q| diffuser_conical(q[0], q[1], q[2], q[3]),
        &[0.05, 0.1, 90.0, 0.02],
        &u,
        &rows,
    );
    assert!(p.output.std_dev >= 0.99 * mc, "{} < {mc}", p.output.std_dev);
}

#[test]
fn given_smooth_functions_when_u_runs_then_std_dev_matches_monte_carlo() {
    let r = contraction_sudden_u(m(0.1, 0.0005), m(0.05, 0.0005)).unwrap();
    let mc = monte_carlo(
        &|p| contraction_sudden(p[0], p[1]),
        &[0.1, 0.05],
        &[0.0005, 0.0005],
        &identity(2),
    );
    assert!((r.std_dev - mc).abs() <= 0.02 * mc, "{} vs {mc}", r.std_dev);
    let r = diffuser_curved_u(m(0.05, 0.0005), m(0.1, 0.0005), m(0.1, 0.002)).unwrap();
    let mc = monte_carlo(
        &|p| diffuser_curved(p[0], p[1], p[2]),
        &[0.05, 0.1, 0.1],
        &[0.0005, 0.0005, 0.002],
        &identity(3),
    );
    assert!((r.std_dev - mc).abs() <= 0.02 * mc, "{} vs {mc}", r.std_dev);
    let r = entrance_beveled_u(m(0.1, 0.0005), m(0.02, 0.0005), m(45.0, 0.5)).unwrap();
    let mc = monte_carlo(
        &|p| entrance_beveled(p[0], p[1], p[2]),
        &[0.1, 0.02, 45.0],
        &[0.0005, 0.0005, 0.5],
        &identity(3),
    );
    assert!((r.std_dev - mc).abs() <= 0.02 * mc, "{} vs {mc}", r.std_dev);
    // Linked d1 and d2 of a conical contraction.
    let corr = [
        [1.0, 0.9, 0.0, 0.0],
        [0.9, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let u = [0.001, 0.001, 1.0, 0.002];
    let p = contraction_conical_propagate([0.1, 0.05, 60.0, 0.02], u, Some(&corr)).unwrap();
    let rows: Vec<Vec<f64>> = corr.iter().map(|r| r.to_vec()).collect();
    let mc = monte_carlo(
        &|q| contraction_conical(q[0], q[1], q[2], q[3]),
        &[0.1, 0.05, 60.0, 0.02],
        &u,
        &rows,
    );
    assert!(
        (p.output.std_dev - mc).abs() <= 0.02 * mc,
        "{} vs {mc}",
        p.output.std_dev
    );
}

#[test]
fn given_a_jump_when_u_runs_then_the_output_is_unavailable() {
    // D1: the angle branches at 20 degrees with beta < 0.5 (the right slope is infinite).
    for angle in [19.8, 20.0, 20.3] {
        unavailable(&diffuser_conical_u(
            m(0.04, 0.0005),
            m(0.1, 0.0005),
            m(angle, 0.5),
            e(0.02),
        ));
        unavailable(&diffuser_conical_propagate(
            [0.04, 0.1, angle, 0.02],
            [0.0, 0.0, 0.5, 0.0],
            None,
        ));
    }
    // D2: the branch at 60 degrees.
    unavailable(&diffuser_conical_u(
        m(0.04, 0.0005),
        m(0.1, 0.0005),
        m(60.2, 0.5),
        e(0.02),
    ));
    // C1: contraction_beveled with equal diameters, or within 2 standard deviations of them.
    unavailable(&contraction_beveled_u(
        e(0.1),
        m(0.1, 0.0005),
        e(0.1),
        e(45.0),
    ));
    unavailable(&contraction_beveled_u(
        m(0.1, 0.0005),
        m(0.0999, 0.0005),
        e(0.1),
        e(45.0),
    ));
    // Far from the seam the result is normal, with no warning.
    let r = diffuser_conical_u(m(0.04, 0.0005), m(0.1, 0.0005), m(30.0, 0.5), e(0.02)).unwrap();
    assert!(r.warning.is_none() && r.std_dev > 0.0);
    let r = contraction_beveled_u(m(0.1, 0.0005), m(0.05, 0.0005), e(0.1), e(45.0)).unwrap();
    assert!(r.warning.is_none() && r.std_dev > 0.0);
    // Exact inputs never need the seam.
    let r = contraction_beveled_u(e(0.1), e(0.1), e(0.1), e(45.0)).unwrap();
    assert_eq!((r.value, r.std_dev), (0.0, 0.0));
}

#[test]
fn given_no_slope_when_u_runs_then_it_is_unavailable_only_where_the_rules_say() {
    // rc = 0: the square root has an infinite slope.
    unavailable(&entrance_rounded_u(m(0.1, 0.001), m(0.0, 0.001)));
    unavailable(&entrance_rounded_propagate([0.1, 0.0], [0.0, 0.0], None));
    unavailable(&contraction_rounded_propagate(
        [0.1, 0.05, 0.0],
        [0.0; 3],
        None,
    ));
    // All inputs exact: `_u` gives the plain value with std_dev 0.
    let r = entrance_rounded_u(e(0.1), e(0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        entrance_rounded::<f64>(0.1, 0.0).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    // l = 0 and angle = 0 of the beveled entrance.
    unavailable(&entrance_beveled_u(m(0.1, 0.001), m(0.0, 0.001), e(45.0)));
    unavailable(&entrance_beveled_u(m(0.1, 0.001), e(0.02), m(0.0, 0.5)));
}

#[test]
fn given_a_known_point_when_propagate_runs_then_the_gradient_is_the_slope() {
    // entrance_angled: K = 0.57 + c (0.30 + 0.20 c), c = cos(angle), at 90 degrees dK/dangle.
    let p = entrance_angled_propagate([90.0_f64], [0.0], None).unwrap();
    let k = core::f64::consts::PI / 180.0;
    assert!((p.gradient[0] + 0.30 * k).abs() < 1e-12);
    // contraction_sudden: scaling both diameters leaves K unchanged.
    let p = contraction_sudden_propagate([0.1_f64, 0.05], [0.0; 2], None).unwrap();
    assert!((p.gradient[0] * 0.1 + p.gradient[1] * 0.05).abs() < 1e-12);
    // Equal diameters of a conical diffuser: K = 0 and the slope is 0 in the diameters.
    let p = diffuser_curved_propagate([0.1, 0.1, 0.2], [0.0; 3], None).unwrap();
    assert_eq!(p.output.value, 0.0);
    assert_eq!(p.gradient[0], 0.0);
}
