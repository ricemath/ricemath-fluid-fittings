//! Checks of the `_propagate` exports of the basis group.

use core::ptr::{null, null_mut};
use ricemath_fluid_fittings::basis::{change_k_basis, pressure_drop};
use ricemath_fluid_fittings_capi::{
    RmFluidfittingsErrorDetail, rm_fluidfittings_change_k_basis_propagate,
    rm_fluidfittings_k_from_pressure_drop_propagate, rm_fluidfittings_pressure_drop_propagate,
};

type Prop = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmFluidfittingsErrorDetail,
) -> i32;

struct Out {
    code: i32,
    value: f64,
    std_dev: f64,
    note: i32,
    grad: [f64; 3],
}

const SENTINEL: f64 = -7.25;

fn call(f: Prop, x: &[f64; 3], u: &[f64; 3], corr: Option<&[f64; 9]>, with_grad: bool) -> Out {
    let mut o = Out {
        code: 0,
        value: SENTINEL,
        std_dev: SENTINEL,
        note: -9,
        grad: [SENTINEL; 3],
    };
    let c = corr.map_or(null(), |c| c.as_ptr());
    let g = if with_grad {
        o.grad.as_mut_ptr()
    } else {
        null_mut()
    };
    // SAFETY: all pointers are valid for the sizes of the contract; the corr is 9 values.
    o.code = unsafe {
        f(
            x.as_ptr(),
            u.as_ptr(),
            c,
            &raw mut o.value,
            &raw mut o.std_dev,
            &raw mut o.note,
            g,
            null_mut(),
        )
    };
    o
}

const ID: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

#[test]
fn nominal_bits_and_identity() {
    let x = [0.5, 0.1, 0.05];
    let u = [0.01, 0.001, 0.001];
    let a = call(
        rm_fluidfittings_change_k_basis_propagate,
        &x,
        &u,
        None,
        true,
    );
    let b = call(
        rm_fluidfittings_change_k_basis_propagate,
        &x,
        &u,
        Some(&ID),
        true,
    );
    assert_eq!(a.code, 0);
    assert_eq!(
        a.value.to_bits(),
        change_k_basis::<f64>(0.5, 0.1, 0.05).unwrap().to_bits()
    );
    assert_eq!(a.std_dev.to_bits(), b.std_dev.to_bits());
    assert_eq!(a.note, 0);
    let var: f64 = (0..3).map(|i| (a.grad[i] * u[i]).powi(2)).sum();
    assert!((a.std_dev - var.sqrt()).abs() <= 1e-12 * a.std_dev);
}

#[test]
fn correlated_exact_and_null_grad() {
    let x = [2.0, 1000.0, 3.0];
    let u = [0.1, 0.0, 0.2];
    let r = [1.0, 0.0, 0.5, 0.0, 1.0, 0.0, 0.5, 0.0, 1.0];
    let a = call(
        rm_fluidfittings_pressure_drop_propagate,
        &x,
        &u,
        Some(&r),
        true,
    );
    let g = [1000.0 * 9.0 * 0.5, 2.0 * 9.0 * 0.5, 2.0 * 1000.0 * 3.0];
    let var: f64 =
        (g[0] * 0.1_f64).powi(2) + (g[2] * 0.2_f64).powi(2) + 2.0 * g[0] * g[2] * 0.1 * 0.2 * 0.5;
    assert_eq!(
        a.value.to_bits(),
        pressure_drop::<f64>(2.0, 1000.0, 3.0).unwrap().to_bits()
    );
    assert!((a.std_dev - var.sqrt()).abs() <= 1e-9 * a.std_dev);
    assert!((a.grad[1] - g[1]).abs() <= 1e-9 * g[1]);
    let n = call(
        rm_fluidfittings_pressure_drop_propagate,
        &x,
        &u,
        Some(&r),
        false,
    );
    assert_eq!((n.code, n.grad[0]), (0, SENTINEL));
    let z = call(
        rm_fluidfittings_pressure_drop_propagate,
        &x,
        &[0.0; 3],
        None,
        true,
    );
    assert_eq!(z.std_dev, 0.0);
    assert!(z.grad.iter().all(|g| *g != 0.0));
}

#[test]
fn near_limit_names_the_input() {
    let x = [1.0, 1000.0, 2.0];
    let u = [0.0, 0.6e3, 0.0];
    let a = call(
        rm_fluidfittings_pressure_drop_propagate,
        &x,
        &u,
        None,
        false,
    );
    assert_eq!((a.code, a.note), (0, 1 + 256 * 2));
}

#[test]
fn errors_leave_outputs() {
    let x = [1.0, 1000.0, 2.0];
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let a = call(
            rm_fluidfittings_k_from_pressure_drop_propagate,
            &x,
            &[0.0, bad, 0.0],
            None,
            true,
        );
        assert_eq!(a.code, 1 + 256 * 2);
        assert_eq!(
            (a.value, a.std_dev, a.note, a.grad[2]),
            (SENTINEL, SENTINEL, -9, SENTINEL)
        );
    }
    let a = call(
        rm_fluidfittings_k_from_pressure_drop_propagate,
        &[1.0, -5.0, 2.0],
        &[0.0; 3],
        None,
        true,
    );
    assert_ne!(a.code, 0);
    assert_eq!(a.value.to_bits(), SENTINEL.to_bits());
    // SAFETY: a null value pointer is rejected before any read.
    let code = unsafe {
        rm_fluidfittings_pressure_drop_propagate(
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
    assert_eq!(code, 4 + 256 * 4);
}
