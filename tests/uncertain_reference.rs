//! Replay of `tests/data/uncertain_reference.tsv` (`tools/oracle/uncertain_reference.py`, mpmath at 50 digits).
//! Relative tolerance 1e-9 for the value and every partial derivative; no function needs more.

use ricemath_fluid_fittings as ff;
use ricemath_fluid_fittings::uncertain::{Propagated, UncertainError};

const DATA: &str = include_str!("data/uncertain_reference.tsv");

type Prop<const N: usize> = Result<Propagated<f64, N>, UncertainError>;

fn run<const N: usize>(x: &[f64], p: &dyn Fn([f64; N], [f64; N]) -> Prop<N>) -> (f64, Vec<f64>) {
    let mut a = [0.0; N];
    a.copy_from_slice(x);
    let r = p(a, [0.0; N]).unwrap();
    (r.output.value, r.gradient.to_vec())
}

fn call(name: &str, x: &[f64]) -> (f64, Vec<f64>) {
    use ff::{nozzle as n, orifice as o, valve as v};
    match name {
        "isa_1932_nozzle_coefficient" => run::<3>(x, &|a, s| {
            n::isa_1932_nozzle_coefficient_propagate(a, s, None)
        }),
        "long_radius_nozzle_coefficient" => run::<3>(x, &|a, s| {
            n::long_radius_nozzle_coefficient_propagate(a, s, None)
        }),
        "venturi_nozzle_coefficient" => run::<2>(x, &|a, s| {
            n::venturi_nozzle_coefficient_propagate(a, s, None)
        }),
        "nozzle_expansibility" => {
            run::<5>(x, &|a, s| n::nozzle_expansibility_propagate(a, s, None))
        }
        "orifice_expansibility" => {
            run::<5>(x, &|a, s| o::orifice_expansibility_propagate(a, s, None))
        }
        "orifice_pressure_loss" => {
            run::<4>(x, &|a, s| o::orifice_pressure_loss_propagate(a, s, None))
        }
        "orifice_loss_coefficient" => {
            run::<3>(x, &|a, s| o::orifice_loss_coefficient_propagate(a, s, None))
        }
        "orifice_quarter_circle_coefficient" => run::<2>(x, &|a, s| {
            o::orifice_quarter_circle_coefficient_propagate(a, s, None)
        }),
        "orifice_coefficient_from_loss" => run::<3>(x, &|a, s| {
            o::orifice_coefficient_from_loss_propagate(a, s, None)
        }),
        "cv_to_kv" => run::<1>(x, &|a, s| v::cv_to_kv_propagate(a, s, None)),
        "kv_to_cv" => run::<1>(x, &|a, s| v::kv_to_cv_propagate(a, s, None)),
        "k_to_kv" => run::<2>(x, &|a, s| v::k_to_kv_propagate(a, s, None)),
        "kv_to_k" => run::<2>(x, &|a, s| v::kv_to_k_propagate(a, s, None)),
        "k_to_cv" => run::<2>(x, &|a, s| v::k_to_cv_propagate(a, s, None)),
        "cv_to_k" => run::<2>(x, &|a, s| v::cv_to_k_propagate(a, s, None)),
        "contraction_sudden" => run::<2>(x, &|a, s| {
            ff::contraction::contraction_sudden_propagate(a, s, None)
        }),
        "contraction_rounded" => run::<3>(x, &|a, s| {
            ff::contraction::contraction_rounded_propagate(a, s, None)
        }),
        "contraction_conical" => run::<4>(x, &|a, s| {
            ff::contraction::contraction_conical_propagate(a, s, None)
        }),
        "contraction_beveled" => run::<4>(x, &|a, s| {
            ff::contraction::contraction_beveled_propagate(a, s, None)
        }),
        "diffuser_conical" => run::<4>(x, &|a, s| {
            ff::diffuser::diffuser_conical_propagate(a, s, None)
        }),
        "diffuser_curved" => run::<3>(x, &|a, s| {
            ff::diffuser::diffuser_curved_propagate(a, s, None)
        }),
        "diffuser_pipe_reducer" => run::<5>(x, &|a, s| {
            ff::diffuser::diffuser_pipe_reducer_propagate(a, s, None)
        }),
        "entrance_rounded" => run::<2>(x, &|a, s| {
            ff::entrance::entrance_rounded_propagate(a, s, None)
        }),
        "entrance_angled" => run::<1>(x, &|a, s| {
            ff::entrance::entrance_angled_propagate(a, s, None)
        }),
        "entrance_beveled" => run::<3>(x, &|a, s| {
            ff::entrance::entrance_beveled_propagate(a, s, None)
        }),
        "entrance_beveled_orifice" => run::<4>(x, &|a, s| {
            ff::entrance::entrance_beveled_orifice_propagate(a, s, None)
        }),
        "entrance_distance" => run::<2>(x, &|a, s| {
            ff::entrance::entrance_distance_propagate(a, s, None)
        }),
        other => panic!("unknown function {other}"),
    }
}

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-9 * want.abs()
}

#[test]
fn given_reference_table_when_replayed_then_values_and_gradients_agree() {
    let mut rows = 0;
    for line in DATA
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let want_value: f64 = cells[1].parse().unwrap();
        let pairs: Vec<(f64, f64)> = cells[2..]
            .chunks(2)
            .map(|c| (c[0].parse().unwrap(), c[1].parse().unwrap()))
            .collect();
        let x: Vec<f64> = pairs.iter().map(|p| p.0).collect();
        let (value, gradient) = call(cells[0], &x);
        assert!(near(value, want_value), "{line}: value {value}");
        for (i, (_, want)) in pairs.iter().enumerate() {
            assert!(near(gradient[i], *want), "{line}: d/dx{i} {}", gradient[i]);
        }
        rows += 1;
    }
    assert_eq!(rows, 58);
}
