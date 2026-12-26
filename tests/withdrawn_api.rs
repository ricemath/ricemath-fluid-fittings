//! Given the owner's decision of 2026-12-25, when a withdrawn function or a dependent form is
//! called, then it returns the withdrawn `NoValue` error; the functions that stay give a value.

use ricemath_fluid_fittings::Error;
use ricemath_fluid_fittings::flow::{
    differential_pressure, differential_pressure_propagate, differential_pressure_u, mass_flow,
    mass_flow_propagate, mass_flow_u,
};
use ricemath_fluid_fittings::meter::{Meter, Taps};
use ricemath_fluid_fittings::nozzle::*;
use ricemath_fluid_fittings::orifice::*;
use ricemath_fluid_fittings::uncertain::{Measured, UncertainError};
use ricemath_fluid_fittings::valve::*;

const REASON: &str = "withdrawn: no clear free source, see docs/WITHDRAWN.md";

fn gone<T: core::fmt::Debug>(r: Result<T, Error>) {
    assert_eq!(r.unwrap_err(), Error::NoValue { reason: REASON });
}

fn gone_u<T: core::fmt::Debug>(r: Result<T, UncertainError>) {
    assert_eq!(
        r.unwrap_err(),
        UncertainError::Plain(Error::NoValue { reason: REASON })
    );
}

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, 0.0).unwrap()
}

#[test]
fn withdrawn_plain_functions_return_the_error_for_good_and_bad_input() {
    for (d, d_o) in [(0.1_f64, 0.05_f64), (-1.0, f64::NAN)] {
        gone(isa_1932_nozzle_coefficient(d, d_o, 1.0e5));
        gone(long_radius_nozzle_coefficient(d, d_o, 1.0e5));
        gone(venturi_nozzle_coefficient(d, d_o));
        gone(orifice_quarter_circle_coefficient(d, d_o));
        gone(cv_to_kv(d));
        gone(kv_to_cv(d));
        gone(k_to_kv(d, d_o));
        gone(kv_to_k(d, d_o));
        for meter in [
            Meter::Isa1932Nozzle,
            Meter::LongRadiusNozzle,
            Meter::VenturiNozzle,
        ] {
            gone(mass_flow(meter, d, d_o, 1e4, 998.0, 1e-3, 1.0));
            gone(differential_pressure(meter, d, d_o, 1.0, 998.0, 1e-3, 1.0));
        }
    }
}

#[test]
fn withdrawn_dependent_forms_return_the_error() {
    let a = [0.1_f64, 0.05, 1.0e5];
    let z3 = [0.0_f64; 3];
    gone_u(isa_1932_nozzle_coefficient_propagate(a, z3, None));
    gone_u(long_radius_nozzle_coefficient_propagate(a, z3, None));
    gone_u(venturi_nozzle_coefficient_propagate(
        [0.1, 0.05],
        [0.0; 2],
        None,
    ));
    gone_u(orifice_quarter_circle_coefficient_propagate(
        [0.1, 0.05],
        [0.0; 2],
        None,
    ));
    gone_u(cv_to_kv_propagate([10.0], [0.0], None));
    gone_u(kv_to_cv_propagate([10.0], [0.0], None));
    gone_u(k_to_kv_propagate([1.0, 0.1], [0.0; 2], None));
    gone_u(kv_to_k_propagate([10.0, 0.1], [0.0; 2], None));
    gone_u(isa_1932_nozzle_coefficient_u(m(0.1), m(0.05), m(1.0e5)));
    gone_u(long_radius_nozzle_coefficient_u(m(0.1), m(0.05), m(1.0e5)));
    gone_u(venturi_nozzle_coefficient_u(m(0.1), m(0.05)));
    gone_u(orifice_quarter_circle_coefficient_u(m(0.1), m(0.05)));
    gone_u(cv_to_kv_u(m(10.0)));
    gone_u(kv_to_cv_u(m(10.0)));
    gone_u(k_to_kv_u(m(1.0), m(0.1)));
    gone_u(kv_to_k_u(m(10.0), m(0.1)));
    let v = [0.1_f64, 0.05, 1.0e4, 998.0, 1e-3, 1.0];
    for meter in [
        Meter::Isa1932Nozzle,
        Meter::LongRadiusNozzle,
        Meter::VenturiNozzle,
    ] {
        gone_u(mass_flow_propagate(meter, v, [0.0; 6], None));
        gone_u(differential_pressure_propagate(meter, v, [0.0; 6], None));
        gone_u(mass_flow_u(
            meter,
            m(v[0]),
            m(v[1]),
            m(v[2]),
            m(v[3]),
            m(v[4]),
            m(v[5]),
        ));
        gone_u(differential_pressure_u(
            meter,
            m(v[0]),
            m(v[1]),
            m(v[2]),
            m(v[3]),
            m(v[4]),
            m(v[5]),
        ));
    }
}

#[test]
fn functions_that_stay_give_a_value() {
    let corner = Meter::Orifice(Taps::Corner);
    let c = orifice_coefficient(0.1_f64, 0.05, 1.0e5, Taps::Corner).unwrap();
    assert!(c > 0.5 && c < 0.7);
    assert!(mass_flow(corner, 0.1_f64, 0.05, 1e4, 998.0, 1e-3, 1.0).unwrap() > 0.0);
    assert!(differential_pressure(corner, 0.1_f64, 0.05, 1.0, 998.0, 1e-3, 1.0).unwrap() > 0.0);
    assert!(orifice_expansibility(0.1_f64, 0.05, 2.0e5, 1.9e5, 1.4).unwrap() < 1.0);
    assert!(orifice_loss_coefficient(0.1_f64, 0.05, 0.61).unwrap() > 0.0);
    assert!(orifice_pressure_loss(0.1_f64, 0.05, 0.61, 1000.0).unwrap() > 0.0);
    assert!(orifice_coefficient_from_loss(0.1_f64, 0.05, 2.0).unwrap() > 0.0);
    assert!(nozzle_expansibility(0.1_f64, 0.05, 2.0e5, 1.9e5, 1.4).unwrap() < 1.0);
    let k = cv_to_k(462.0_f64, 0.1).unwrap();
    assert!((k - 1.0012).abs() < 2e-4, "{k}");
    let cv = k_to_cv(1.0_f64, 0.1).unwrap();
    assert!((cv - 462.28).abs() < 0.5, "{cv}");
}
