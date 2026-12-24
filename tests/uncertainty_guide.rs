//! The guide page for numbers with an uncertainty: its Rust example is run and its output is compared.

use ricemath_fluid_fittings::change_k_basis;
use ricemath_fluid_fittings::pressure_drop;
use ricemath_fluid_fittings::uncertain::Measured;
use ricemath_fluid_fittings::basis::{change_k_basis_u, pressure_drop_u};

#[test]
fn probe() {
    let plain = change_k_basis(0.5_f64, 0.025, 0.05).unwrap();
    let k1 = Measured::new(0.5_f64, 0.05).unwrap();
    let d1 = Measured::new(0.025, 0.0005).unwrap();
    let r = change_k_basis_u(k1, d1, Measured::exact(0.05)).unwrap();
    println!("plain = {plain}");
    println!("U = {}", r.value);
    println!("equal = {}", plain == r.value);
    println!("std_dev = {:.4}", r.std_dev);
    let w = pressure_drop_u(
        Measured::exact(0.5_f64),
        Measured::new(1.0, 0.6).unwrap(),
        Measured::exact(2.0),
    )
    .unwrap();
    println!("{w}");
    let _ = pressure_drop(0.5_f64, 1.0, 2.0);
}
