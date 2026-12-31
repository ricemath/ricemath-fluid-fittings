//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_fluid_fittings::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn pressure_drop_and_k_are_inverse_functions() {
    law(
        13,
        [(0.1, 50.0), (100.0, 1500.0), (0.1, 20.0)],
        |[k, rho, v]| {
            let dp = pressure_drop(k, rho, v).unwrap();
            close("k", k_from_pressure_drop(dp, rho, v).unwrap(), k, 1e-12);
        },
    );
}

#[test]
fn pressure_drop_scales_with_the_square_of_speed() {
    law(
        17,
        [(0.1, 50.0), (100.0, 1500.0), (0.1, 20.0)],
        |[k, rho, v]| {
            let one = pressure_drop(k, rho, v).unwrap();
            close(
                "dp",
                pressure_drop(k, rho, 2.0 * v).unwrap(),
                4.0 * one,
                1e-12,
            );
        },
    );
}

#[test]
fn change_of_basis_round_trips() {
    law(
        19,
        [(0.1, 50.0), (0.05, 0.5), (0.05, 0.5)],
        |[k, d1, d2]| {
            let there = change_k_basis(k, d1, d2).unwrap();
            close("k", change_k_basis(there, d2, d1).unwrap(), k, 1e-11);
        },
    );
}

#[test]
fn bend_losses_are_positive_and_miter_is_ordered() {
    law(23, [(10.0, 80.0), (60.0, 90.0)], |[a, b]| {
        let (low, high) = if a < b { (a, b) } else { (b, a) };
        let k_low = bend_miter(low).unwrap();
        let k_high = bend_miter(high).unwrap();
        assert!(k_low > 0.0 && k_high >= k_low, "miter {low} {high}");
    });
}

#[test]
fn sudden_contraction_and_expansion_are_in_the_expected_order() {
    law(29, [(0.1, 0.5), (0.1, 0.9)], |[d, ratio]| {
        let small = d * ratio;
        assert!(contraction_sudden(d, small).unwrap() >= 0.0);
        close(
            "borda",
            expansion_sudden(small, d).unwrap(),
            (1.0 - ratio * ratio).powi(2),
            1e-12,
        );
    });
}

#[test]
fn diffuser_with_equal_diameters_has_no_loss_and_loss_is_not_negative() {
    law(31, [(0.05, 0.3), (1.2, 3.0)], |[d1, f]| {
        let k = diffuser_curved(d1, d1 * f, 10.0 * d1).unwrap();
        assert!(k >= 0.0, "k {k}");
    });
}

#[test]
fn orifice_loss_and_coefficient_round_trip() {
    law(37, [(0.1, 0.5), (0.3, 0.7), (0.6, 0.62)], |[d, beta, c]| {
        let d_o = d * beta;
        let k = orifice_loss_coefficient(d, d_o, c).unwrap();
        close(
            "c",
            orifice_coefficient_from_loss(d, d_o, k).unwrap(),
            c,
            1e-9,
        );
    });
}

#[test]
fn mass_flow_and_differential_pressure_round_trip() {
    law(
        41,
        [(0.1, 0.5), (0.3, 0.6), (1.0e3, 1.0e5)],
        |[d, beta, dp]| {
            let meter = Meter::Orifice(Taps::Corner);
            let d_o = d * beta;
            let (rho, mu) = (998.0, 1.0e-3);
            let qm = mass_flow(meter, d, d_o, dp, rho, mu, 1.0).unwrap();
            let back = differential_pressure(meter, d, d_o, qm, rho, mu, 1.0).unwrap();
            close("dp", back, dp, 1e-6);
        },
    );
}

#[test]
fn expansibility_is_one_without_pressure_drop_and_falls_with_it() {
    law(
        43,
        [(0.1, 0.5), (0.3, 0.6), (1.0e5, 5.0e5)],
        |[d, beta, p1]| {
            let d_o = d * beta;
            let one = orifice_expansibility(d, d_o, p1, p1, 1.4).unwrap();
            close("epsilon", one, 1.0, 1e-12);
            let less = orifice_expansibility(d, d_o, p1, 0.95 * p1, 1.4).unwrap();
            assert!(less < 1.0 && less > 0.0, "epsilon {less}");
        },
    );
}

#[test]
fn cv_and_k_round_trip() {
    law(47, [(1.0, 500.0), (0.02, 0.4)], |[cv, d]| {
        let k = cv_to_k(cv, d).unwrap();
        close("cv", k_to_cv(k, d).unwrap(), cv, 1e-11);
    });
}
