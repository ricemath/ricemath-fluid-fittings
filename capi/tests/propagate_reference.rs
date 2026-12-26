//! Replay of `tests/data/uncertain_reference.tsv` through the `_propagate` exports, plus seam,
//! near-limit, error and concurrency checks of the generic exports.

use core::ptr::{null, null_mut};
use ricemath_fluid_fittings_capi as c;

const DATA: &str = include_str!("../../tests/data/uncertain_reference.tsv");
const SENTINEL: f64 = -7.25;

type Prop = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut c::RmFluidfittingsErrorDetail,
) -> i32;

#[derive(Debug)]
struct Out {
    code: i32,
    value: f64,
    std_dev: f64,
    note: i32,
    grad: Vec<f64>,
}

fn call(f: Prop, x: &[f64], u: &[f64], corr: Option<&[f64]>, grad: bool) -> Out {
    let mut o = Out {
        code: 0,
        value: SENTINEL,
        std_dev: SENTINEL,
        note: -9,
        grad: vec![SENTINEL; x.len()],
    };
    let cp = corr.map_or(null(), <[f64]>::as_ptr);
    let gp = if grad {
        o.grad.as_mut_ptr()
    } else {
        null_mut()
    };
    // SAFETY: `x` and `u` hold n values, `corr` holds n * n or is null, outputs are writable.
    o.code = unsafe {
        f(
            x.as_ptr(),
            u.as_ptr(),
            cp,
            &raw mut o.value,
            &raw mut o.std_dev,
            &raw mut o.note,
            gp,
            null_mut(),
        )
    };
    o
}

macro_rules! table {
    ($($n:ident => $s:literal),*) => {
        fn lookup(name: &str) -> Prop {
            match name {
                $($s => c::$n,)*
                other => panic!("unknown function {other}"),
            }
        }
        const NAMES: usize = [$($s),*].len();
    };
}

table!(
    rm_fluidfittings_isa_1932_nozzle_coefficient_propagate => "isa_1932_nozzle_coefficient",
    rm_fluidfittings_long_radius_nozzle_coefficient_propagate => "long_radius_nozzle_coefficient",
    rm_fluidfittings_venturi_nozzle_coefficient_propagate => "venturi_nozzle_coefficient",
    rm_fluidfittings_nozzle_expansibility_propagate => "nozzle_expansibility",
    rm_fluidfittings_orifice_expansibility_propagate => "orifice_expansibility",
    rm_fluidfittings_orifice_pressure_loss_propagate => "orifice_pressure_loss",
    rm_fluidfittings_orifice_loss_coefficient_propagate => "orifice_loss_coefficient",
    rm_fluidfittings_orifice_quarter_circle_coefficient_propagate => "orifice_quarter_circle_coefficient",
    rm_fluidfittings_orifice_coefficient_from_loss_propagate => "orifice_coefficient_from_loss",
    rm_fluidfittings_cv_to_kv_propagate => "cv_to_kv",
    rm_fluidfittings_kv_to_cv_propagate => "kv_to_cv",
    rm_fluidfittings_k_to_kv_propagate => "k_to_kv",
    rm_fluidfittings_kv_to_k_propagate => "kv_to_k",
    rm_fluidfittings_k_to_cv_propagate => "k_to_cv",
    rm_fluidfittings_cv_to_k_propagate => "cv_to_k",
    rm_fluidfittings_contraction_sudden_propagate => "contraction_sudden",
    rm_fluidfittings_contraction_rounded_propagate => "contraction_rounded",
    rm_fluidfittings_contraction_conical_propagate => "contraction_conical",
    rm_fluidfittings_contraction_beveled_propagate => "contraction_beveled",
    rm_fluidfittings_diffuser_conical_propagate => "diffuser_conical",
    rm_fluidfittings_diffuser_curved_propagate => "diffuser_curved",
    rm_fluidfittings_diffuser_pipe_reducer_propagate => "diffuser_pipe_reducer",
    rm_fluidfittings_entrance_rounded_propagate => "entrance_rounded",
    rm_fluidfittings_entrance_angled_propagate => "entrance_angled",
    rm_fluidfittings_entrance_beveled_propagate => "entrance_beveled",
    rm_fluidfittings_entrance_beveled_orifice_propagate => "entrance_beveled_orifice",
    rm_fluidfittings_entrance_distance_propagate => "entrance_distance"
);

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-9 * want.abs()
}

type Row = (String, f64, Vec<f64>, Vec<f64>);

fn rows() -> Vec<Row> {
    let mut out = Vec::new();
    for l in DATA
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let mut cells = l.split('\t');
        let name = cells.next().unwrap_or_default().to_string();
        let mut nums = cells.map(|s| s.parse::<f64>().unwrap_or(f64::NAN));
        let value = nums.next().unwrap_or(f64::NAN);
        let (mut x, mut g) = (Vec::new(), Vec::new());
        while let (Some(a), Some(b)) = (nums.next(), nums.next()) {
            x.push(a);
            g.push(b);
        }
        out.push((name, value, x, g));
    }
    out
}

#[test]
fn given_the_reference_when_replayed_through_c_then_every_function_agrees() {
    let mut seen = std::collections::BTreeSet::new();
    let mut count = 0;
    for (name, value, x, g) in rows() {
        let u = vec![0.0; x.len()];
        let a = call(lookup(&name), &x, &u, None, true);
        assert_eq!((a.code, a.note), (0, 0), "{name}");
        assert!(near(a.value, value), "{name}: value {}", a.value);
        assert_eq!(a.std_dev, 0.0);
        for (i, w) in g.iter().enumerate() {
            let ok = if *w == 0.0 {
                a.grad[i].abs() < 1e-12
            } else {
                near(a.grad[i], *w)
            };
            assert!(ok, "{name}: gradient {i}: {} vs {w}", a.grad[i]);
        }
        seen.insert(name);
        count += 1;
    }
    assert_eq!(count, 39);
    assert_eq!(seen.len(), NAMES);
}

#[test]
fn given_the_reference_when_propagated_then_variance_follows_the_covariance_sum() {
    for (name, _, x, _) in rows() {
        let n = x.len();
        let u: Vec<f64> = x.iter().map(|v| 0.0001 * v.abs()).collect();
        let mut full = vec![0.5; n * n];
        for i in 0..n {
            full[i * n + i] = 1.0;
        }
        let a = call(lookup(&name), &x, &u, Some(&full), true);
        if a.code != 0 || a.note != 0 {
            continue;
        }
        let mut var = 0.0;
        for i in 0..n {
            for j in 0..n {
                var += a.grad[i] * a.grad[j] * u[i] * u[j] * full[i * n + j];
            }
        }
        assert!(near(a.std_dev, var.sqrt()), "{name}");
        let ident: Vec<f64> = (0..n * n)
            .map(|k| f64::from(u8::from(k / n == k % n)))
            .collect();
        let with = call(lookup(&name), &x, &u, Some(&ident), true);
        let none = call(lookup(&name), &x, &u, None, true);
        assert_eq!(with.std_dev.to_bits(), none.std_dev.to_bits(), "{name}");
    }
}

#[test]
fn given_a_jump_when_propagated_then_the_only_output_fails_and_memory_is_kept() {
    let f = lookup("diffuser_conical");
    for angle in [19.8, 20.0, 20.3] {
        let a = call(
            f,
            &[0.04, 0.1, angle, 0.02],
            &[0.0, 0.0, 0.5, 0.0],
            None,
            true,
        );
        assert_ne!(a.code, 0, "{a:?}");
        assert_eq!(
            (a.value.to_bits(), a.std_dev.to_bits(), a.note),
            (SENTINEL.to_bits(), SENTINEL.to_bits(), -9)
        );
        assert!(a.grad.iter().all(|g| g.to_bits() == SENTINEL.to_bits()));
    }
}

#[test]
fn given_bad_deviations_or_null_pointers_when_propagated_then_outputs_are_kept() {
    let f = lookup("contraction_sudden");
    let x = [0.1, 0.05];
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let a = call(f, &x, &[0.0, bad], None, true);
        assert_ne!(a.code, 0);
        assert_eq!((a.value, a.std_dev, a.note), (SENTINEL, SENTINEL, -9));
    }
    // SAFETY: the export must reject null required pointers before any access.
    let code = unsafe {
        f(
            null(),
            null(),
            null(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert_ne!(code, 0);
    let a = call(f, &[-1.0, 0.05], &[0.0, 0.0], None, true);
    assert_ne!(a.code, 0);
    assert_eq!(a.value.to_bits(), SENTINEL.to_bits());
}

#[test]
fn given_an_input_near_its_limit_when_propagated_then_the_note_names_it() {
    let f = lookup("contraction_sudden");
    let a = call(f, &[0.1, 0.05], &[0.0, 0.03], None, true);
    assert_eq!(a.code, 0, "{a:?}");
    assert_eq!(a.note, 1 + 256 * 2, "{a:?}");
    assert!(a.value.is_finite() && a.std_dev > 0.0);
    let far = call(f, &[0.1, 0.05], &[0.0, 0.001], None, true);
    assert_eq!((far.code, far.note), (0, 0));
}

#[test]
fn given_four_threads_when_propagated_with_and_without_gradient_then_results_are_own() {
    let handles: Vec<_> = (0..4)
        .map(|t| {
            std::thread::spawn(move || {
                let x = [0.1 + 0.01 * f64::from(t), 0.05];
                let u = [0.001, 0.0005];
                let f = lookup("contraction_sudden");
                let want = call(f, &x, &u, None, true);
                for k in 0..500 {
                    let a = call(f, &x, &u, None, k % 2 == 0);
                    assert_eq!(a.code, 0);
                    assert_eq!(a.value.to_bits(), want.value.to_bits());
                    assert_eq!(a.std_dev.to_bits(), want.std_dev.to_bits());
                    assert_eq!(a.note, want.note);
                    if k % 2 == 0 {
                        assert_eq!(a.grad, want.grad);
                    } else {
                        assert!(a.grad.iter().all(|g| g.to_bits() == SENTINEL.to_bits()));
                    }
                }
                want.value
            })
        })
        .collect();
    let values: Vec<f64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(values.windows(2).all(|w| w[0].to_bits() != w[1].to_bits()));
}
