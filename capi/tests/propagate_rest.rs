//! Checks of the `_propagate` exports of every other in-scope function: each export returns the
//! bits of the Rust propagation, with the identity matrix and with a null matrix alike.

use core::ptr::{null, null_mut};
use ricemath_fluid_fittings::uncertain::{Propagated, UncertainError};
use ricemath_fluid_fittings::{Meter, Taps, flow};
use ricemath_fluid_fittings::{
    bend, contraction, diffuser, entrance, expansion, nozzle, orifice, valve,
};
use ricemath_fluid_fittings_capi as c;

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

type Rust<const N: usize> =
    fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, UncertainError>;

struct Out {
    code: i32,
    value: f64,
    std_dev: f64,
    note: i32,
    grad: Vec<f64>,
}

const SENTINEL: f64 = -7.25;

fn run(call: impl FnOnce(*mut f64, *mut f64, *mut i32, *mut f64) -> i32, n: usize) -> Out {
    let mut o = Out {
        code: 0,
        value: SENTINEL,
        std_dev: SENTINEL,
        note: -9,
        grad: vec![SENTINEL; n],
    };
    o.code = call(
        &raw mut o.value,
        &raw mut o.std_dev,
        &raw mut o.note,
        o.grad.as_mut_ptr(),
    );
    o
}

fn identity<const N: usize>() -> Vec<f64> {
    (0..N * N)
        .map(|k| if k / N == k % N { 1.0 } else { 0.0 })
        .collect()
}

fn same<const M: usize>(a: &Out, p: &Propagated<f64, M>, n: usize, grad: &[f64]) {
    assert_eq!(a.code, 0);
    assert_eq!(a.value.to_bits(), p.output.value.to_bits());
    assert_eq!(a.std_dev.to_bits(), p.output.std_dev.to_bits());
    assert_eq!(a.grad.len(), n);
    for (g, w) in a.grad.iter().zip(grad) {
        assert_eq!(g.to_bits(), w.to_bits());
    }
}

/// One export against its Rust function with 1 percent standard deviations.
fn check<const N: usize>(f: Prop, r: Rust<N>, x: [f64; N]) {
    let mut u = [0.0; N];
    for (d, v) in u.iter_mut().zip(&x) {
        *d = 0.01 * v.abs();
    }
    // The first input is exact, so exact inputs keep their gradient entry.
    u[0] = 0.0;
    let want = r(x, u, None).unwrap();
    let id = identity::<N>();
    for corr in [null(), id.as_ptr()] {
        // SAFETY: `x` and `u` hold N values, `id` holds N * N, each out pointer is writable.
        let a = run(
            |v, s, n, g| unsafe { f(x.as_ptr(), u.as_ptr(), corr, v, s, n, g, null_mut()) },
            N,
        );
        same(&a, &want, N, &want.gradient);
        assert_eq!(a.note == 0, want.output.warning.is_none());
        assert!(a.grad.iter().all(|g| g.is_finite()));
    }
    // A bad deviation leaves every output untouched.
    let mut bad = u;
    bad[N - 1] = f64::NAN;
    // SAFETY: as above.
    let a = run(
        |v, s, n, g| unsafe { f(x.as_ptr(), bad.as_ptr(), null(), v, s, n, g, null_mut()) },
        N,
    );
    assert_ne!(a.code, 0);
    assert_eq!(
        (a.value, a.std_dev, a.note, a.grad[0]),
        (SENTINEL, SENTINEL, -9, SENTINEL)
    );
    // A null value pointer is an error.
    // SAFETY: a null pointer is rejected before any read.
    let a = run(
        |v, s, n, g| unsafe { f(null(), u.as_ptr(), null(), v, s, n, g, null_mut()) },
        N,
    );
    assert_ne!(a.code, 0);
    assert_eq!(a.value.to_bits(), SENTINEL.to_bits());
}

#[test]
fn every_plain_export_matches_rust() {
    check(
        c::rm_fluidfittings_orifice_expansibility_propagate,
        orifice::orifice_expansibility_propagate::<f64>,
        [0.1, 0.05, 2e5, 1.8e5, 1.4],
    );
    check(
        c::rm_fluidfittings_orifice_pressure_loss_propagate,
        orifice::orifice_pressure_loss_propagate::<f64>,
        [0.1, 0.05, 0.6, 1e4],
    );
    check(
        c::rm_fluidfittings_orifice_loss_coefficient_propagate,
        orifice::orifice_loss_coefficient_propagate::<f64>,
        [0.1, 0.05, 0.6],
    );
    check(
        c::rm_fluidfittings_orifice_quarter_circle_coefficient_propagate,
        orifice::orifice_quarter_circle_coefficient_propagate::<f64>,
        [0.1, 0.05],
    );
    check(
        c::rm_fluidfittings_orifice_coefficient_from_loss_propagate,
        orifice::orifice_coefficient_from_loss_propagate::<f64>,
        [0.1, 0.05, 2.0],
    );
    check(
        c::rm_fluidfittings_bend_rounded_propagate,
        bend::bend_rounded_propagate::<f64>,
        [0.1, 0.15, 90.0, 0.02],
    );
    check(
        c::rm_fluidfittings_bend_miter_propagate,
        bend::bend_miter_propagate::<f64>,
        [60.0],
    );
    check(
        c::rm_fluidfittings_contraction_sudden_propagate,
        contraction::contraction_sudden_propagate::<f64>,
        [0.2, 0.1],
    );
    check(
        c::rm_fluidfittings_contraction_rounded_propagate,
        contraction::contraction_rounded_propagate::<f64>,
        [0.2, 0.1, 0.02],
    );
    check(
        c::rm_fluidfittings_contraction_conical_propagate,
        contraction::contraction_conical_propagate::<f64>,
        [0.2, 0.1, 30.0, 0.02],
    );
    check(
        c::rm_fluidfittings_contraction_beveled_propagate,
        contraction::contraction_beveled_propagate::<f64>,
        [0.2, 0.1, 0.05, 30.0],
    );
    check(
        c::rm_fluidfittings_diffuser_conical_propagate,
        diffuser::diffuser_conical_propagate::<f64>,
        [0.1, 0.2, 10.0, 0.02],
    );
    check(
        c::rm_fluidfittings_diffuser_curved_propagate,
        diffuser::diffuser_curved_propagate::<f64>,
        [0.1, 0.2, 0.5],
    );
    check(
        c::rm_fluidfittings_diffuser_pipe_reducer_propagate,
        diffuser::diffuser_pipe_reducer_propagate::<f64>,
        [0.1, 0.2, 0.5, 0.02, 0.02],
    );
    check(
        c::rm_fluidfittings_entrance_rounded_propagate,
        entrance::entrance_rounded_propagate::<f64>,
        [0.1, 0.02],
    );
    check(
        c::rm_fluidfittings_entrance_angled_propagate,
        entrance::entrance_angled_propagate::<f64>,
        [45.0],
    );
    check(
        c::rm_fluidfittings_entrance_beveled_propagate,
        entrance::entrance_beveled_propagate::<f64>,
        [0.1, 0.05, 30.0],
    );
    check(
        c::rm_fluidfittings_entrance_beveled_orifice_propagate,
        entrance::entrance_beveled_orifice_propagate::<f64>,
        [0.1, 0.05, 0.05, 30.0],
    );
    check(
        c::rm_fluidfittings_entrance_distance_propagate,
        entrance::entrance_distance_propagate::<f64>,
        [0.1, 0.05],
    );
    check(
        c::rm_fluidfittings_expansion_sudden_propagate,
        expansion::expansion_sudden_propagate::<f64>,
        [0.1, 0.2],
    );
    check(
        c::rm_fluidfittings_isa_1932_nozzle_coefficient_propagate,
        nozzle::isa_1932_nozzle_coefficient_propagate::<f64>,
        [0.1, 0.05, 1e5],
    );
    check(
        c::rm_fluidfittings_long_radius_nozzle_coefficient_propagate,
        nozzle::long_radius_nozzle_coefficient_propagate::<f64>,
        [0.1, 0.05, 1e5],
    );
    check(
        c::rm_fluidfittings_venturi_nozzle_coefficient_propagate,
        nozzle::venturi_nozzle_coefficient_propagate::<f64>,
        [0.1, 0.05],
    );
    check(
        c::rm_fluidfittings_nozzle_expansibility_propagate,
        nozzle::nozzle_expansibility_propagate::<f64>,
        [0.1, 0.05, 2e5, 1.8e5, 1.4],
    );
    check(
        c::rm_fluidfittings_cv_to_kv_propagate,
        valve::cv_to_kv_propagate::<f64>,
        [10.0],
    );
    check(
        c::rm_fluidfittings_kv_to_cv_propagate,
        valve::kv_to_cv_propagate::<f64>,
        [10.0],
    );
    check(
        c::rm_fluidfittings_k_to_kv_propagate,
        valve::k_to_kv_propagate::<f64>,
        [2.0, 0.05],
    );
    check(
        c::rm_fluidfittings_kv_to_k_propagate,
        valve::kv_to_k_propagate::<f64>,
        [10.0, 0.05],
    );
    check(
        c::rm_fluidfittings_k_to_cv_propagate,
        valve::k_to_cv_propagate::<f64>,
        [2.0, 0.05],
    );
    check(
        c::rm_fluidfittings_cv_to_k_propagate,
        valve::cv_to_k_propagate::<f64>,
        [10.0, 0.05],
    );
}

#[test]
fn taps_and_meter_codes() {
    let x = [0.1, 0.05, 1e5];
    let u = [0.0, 0.0005, 1e3];
    for (code, taps) in [(0, Taps::Corner), (1, Taps::Flange), (2, Taps::DAndHalfD)] {
        let want = orifice::orifice_coefficient_propagate::<f64>(x, u, taps, None).unwrap();
        // SAFETY: the arrays hold 3 values; each out pointer is writable.
        let a = run(
            |v, s, n, g| unsafe {
                c::rm_fluidfittings_orifice_coefficient_propagate(
                    x.as_ptr(),
                    u.as_ptr(),
                    code,
                    null(),
                    v,
                    s,
                    n,
                    g,
                    null_mut(),
                )
            },
            3,
        );
        same(&a, &want, 3, &want.gradient);
    }
    // SAFETY: as above.
    let a = run(
        |v, s, n, g| unsafe {
            c::rm_fluidfittings_orifice_coefficient_propagate(
                x.as_ptr(),
                u.as_ptr(),
                9,
                null(),
                v,
                s,
                n,
                g,
                null_mut(),
            )
        },
        3,
    );
    assert_ne!(a.code, 0);
    assert_eq!((a.value, a.note, a.grad[2]), (SENTINEL, -9, SENTINEL));

    let m = [0.1, 0.05, 100.0, 998.0, 1e-3, 1.0];
    let mu = [0.0, 0.0005, 1.0, 1.0, 1e-5, 0.0];
    for (code, meter) in [
        (0, Meter::Orifice(Taps::Corner)),
        (3, Meter::Isa1932Nozzle),
        (5, Meter::VenturiNozzle),
    ] {
        let want = flow::mass_flow_propagate::<f64>(meter, m, mu, None).unwrap();
        // SAFETY: the arrays hold 6 values; each out pointer is writable.
        let a = run(
            |v, s, n, g| unsafe {
                c::rm_fluidfittings_mass_flow_propagate(
                    code,
                    m.as_ptr(),
                    mu.as_ptr(),
                    null(),
                    v,
                    s,
                    n,
                    g,
                    null_mut(),
                )
            },
            6,
        );
        same(&a, &want, 6, &want.gradient);
        let q = [0.1, 0.05, 0.8, 998.0, 1e-3, 1.0];
        let want = flow::differential_pressure_propagate::<f64>(meter, q, mu, None).unwrap();
        // SAFETY: as above.
        let a = run(
            |v, s, n, g| unsafe {
                c::rm_fluidfittings_differential_pressure_propagate(
                    code,
                    q.as_ptr(),
                    mu.as_ptr(),
                    null(),
                    v,
                    s,
                    n,
                    g,
                    null_mut(),
                )
            },
            6,
        );
        same(&a, &want, 6, &want.gradient);
    }
    // SAFETY: as above.
    let a = run(
        |v, s, n, g| unsafe {
            c::rm_fluidfittings_mass_flow_propagate(
                6,
                m.as_ptr(),
                mu.as_ptr(),
                null(),
                v,
                s,
                n,
                g,
                null_mut(),
            )
        },
        6,
    );
    assert_ne!(a.code, 0);
    assert_eq!((a.value, a.note, a.grad[5]), (SENTINEL, -9, SENTINEL));
}
