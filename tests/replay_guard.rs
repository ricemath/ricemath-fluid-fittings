//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the monotonic runs of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use ricemath_fluid_fittings::expansion::expansion_sudden;
use ricemath_fluid_fittings::valve::{cv_to_kv, k_to_kv};
use ricemath_fluid_fittings::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("k_to_kv", |a| {
        k_to_kv(a[0], a[1]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("cv_to_kv", |a| cv_to_kv(a[0]).map(|v| v * (1.0 + 1e-5)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("cv_to_kv", |a| Ok(a[0] * 0.864_977_655_442_301_8));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("expansion_sudden", |a| {
        expansion_sudden(a[0], a[1]).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "d",
                reason: "test",
            },
            other => other,
        })
    });
}

/// The plain form `(1 - beta * beta)^2` loses the bits of `1 - beta^2` near `beta = 1`: the
/// fixture rows reject it (`PLAN.md`, hard cases).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_borda_carnot_form() {
    common::replay::<f64, _>("expansion_sudden", |a| {
        expansion_sudden(a[0], a[1]).map(|_| {
            let b = a[0] / a[1];
            (1.0 - b * b) * (1.0 - b * b)
        })
    });
}

/// A loss coefficient that rises where the oracle falls fails route P (and route O).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_direction() {
    common::replay::<f64, _>("cv_to_kv", |a| cv_to_kv(a[0]).map(|v| 1.0 / v));
}

/// The oracle of one fixture file: the value or the error of each row, by the function and
/// the bits of the arguments.
struct Oracle {
    map: HashMap<(String, Vec<u64>), Result<f64, String>>,
}

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let map = common::rows::<T>()
            .into_iter()
            .map(|r| {
                let v = r.error.clone().map_or(Ok(r.o), Err);
                ((r.function, bits(&r.args)), v)
            })
            .collect();
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, a: &[T]) -> Result<T, Error> {
        let key: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
        match self.map.get(&(function.to_string(), bits(&key))) {
            Some(Ok(o)) => Ok(T::from_f64(*o)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{function}: no row for {key:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 24] = [
    "angle", "c", "cv", "d", "d1", "d2", "d_o", "dp", "epsilon", "fd", "k", "k1", "kappa", "kv",
    "l", "mu", "p1", "p2", "qm", "rc", "re_d", "rho", "t", "v",
];

fn helper_accepts_the_oracle<T: Float>() -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut functions: Vec<String> = common::rows::<T>()
        .into_iter()
        .map(|r| r.function)
        .collect();
    functions.dedup();
    let mut total = (0, 0, 0);
    for function in &functions {
        let (rows, errors, x) =
            common::replay::<T, _>(function, |a| oracle.get(function, a)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    assert_eq!(functions.len(), 32);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), TOTAL_F64);
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), TOTAL_F32);
}

const TOTAL_F64: (usize, usize, usize) = (2905, 445, 2068);
const TOTAL_F32: (usize, usize, usize) = (2857, 445, 2034);
