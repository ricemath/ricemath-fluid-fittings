//! Meter flow fixture replay on routes O, X and P, and independent flow properties.

mod common;

use ricemath_fluid_fittings::flow::{differential_pressure, mass_flow};
use ricemath_fluid_fittings::meter::{Meter, Taps};
use ricemath_fluid_fittings::{Error, Float};

type Counts = (usize, usize, usize);

fn replay_all<T: Float>() -> [Counts; 2] {
    [
        common::replay::<T, _>("mass_flow", |a| {
            mass_flow(
                common::meter(a[0].to_f64()),
                a[1],
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
            )
        })
        .counts(),
        common::replay::<T, _>("differential_pressure", |a| {
            differential_pressure(
                common::meter(a[0].to_f64()),
                a[1],
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
            )
        })
        .counts(),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(356, 32, 312), (175, 31, 124)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(356, 32, 312), (175, 31, 124)]);
}

const METERS: [Meter; 6] = [
    Meter::Orifice(Taps::Corner),
    Meter::Orifice(Taps::Flange),
    Meter::Orifice(Taps::DAndHalfD),
    Meter::Isa1932Nozzle,
    Meter::LongRadiusNozzle,
    Meter::VenturiNozzle,
];

/// Given water and beta 0.5, when pressure is recovered from flow, then it agrees within 1e-12.
#[test]
fn pressure_round_trips() {
    for meter in METERS {
        for dp in [1e2_f64, 1e4, 1e5] {
            let qm = mass_flow(meter, 0.1, 0.05, dp, 998.0, 1e-3, 1.0).unwrap();
            let recovered = differential_pressure(meter, 0.1, 0.05, qm, 998.0, 1e-3, 1.0).unwrap();
            assert!(
                (recovered - dp).abs() <= 1e-12 * dp,
                "{meter:?}: {dp} {recovered}"
            );
        }
    }
}

/// Given a venturi nozzle, when pressure quadruples, then flow doubles within 1e-14.
#[test]
fn venturi_square_root_scaling() {
    for dp in [1e2_f64, 1e4, 1e5] {
        let qm = mass_flow(Meter::VenturiNozzle, 0.1, 0.05, dp, 998.0, 1e-3, 1.0).unwrap();
        let doubled =
            mass_flow(Meter::VenturiNozzle, 0.1, 0.05, 4.0 * dp, 998.0, 1e-3, 1.0).unwrap();
        assert!((doubled - 2.0 * qm).abs() <= 1e-14 * 2.0 * qm);
    }
}

/// Given each meter, when pressure rises, then its mass flow rises.
#[test]
fn flow_rises_with_pressure() {
    for meter in METERS {
        let mut previous = 0.0;
        for dp in [1e2_f64, 1e4, 1e5] {
            let qm = mass_flow(meter, 0.1, 0.05, dp, 998.0, 1e-3, 1.0).unwrap();
            assert!(qm > previous, "{meter:?}: {qm} {previous}");
            previous = qm;
        }
    }
}

/// Given invalid inputs, when either function runs, then it names the first bad argument.
#[test]
fn input_checks() {
    for solve in [mass_flow::<f64>, differential_pressure::<f64>] {
        for meter in METERS {
            for epsilon in [0.0, 1.5] {
                assert!(matches!(
                    solve(meter, 0.1, 0.05, 100.0, 998.0, 1e-3, epsilon),
                    Err(Error::InvalidInput {
                        name: "epsilon",
                        ..
                    })
                ));
            }
            for d_o in [0.1, 0.2] {
                assert!(matches!(
                    solve(meter, 0.1, d_o, 100.0, 998.0, 1e-3, 1.0),
                    Err(Error::InvalidInput { name: "d_o", .. })
                ));
            }
            assert!(matches!(
                solve(meter, 0.1, 0.05, 100.0, 998.0, 0.0, 1.0),
                Err(Error::InvalidInput { name: "mu", .. })
            ));
            assert!(matches!(
                solve(meter, 0.1, 0.05, 100.0, f64::NAN, 0.0, 0.0),
                Err(Error::InvalidInput { name: "rho", .. })
            ));
        }
    }
}
