//! Temporary generator.
use ricemath_fluid_fittings::*;
#[test]
fn qs1() -> Result<(), Error> {
    let inlet_diameter_m = 0.05_f64;
    let outlet_diameter_m = 0.10;
    let density_kg_m3 = 1000.0;
    let inlet_velocity_m_s = 2.0;
    let k = expansion_sudden(inlet_diameter_m, outlet_diameter_m)?;
    let dp_pa = pressure_drop(k, density_kg_m3, inlet_velocity_m_s)?;
    println!("@@qs1\tK = {k:?}, pressure drop = {dp_pa:?} Pa");
    Ok(())
}

#[test]
fn qs2() {
    match expansion_sudden(0.10_f64, 0.05) {
        Ok(k) => println!("@@qs2\tK = {k:?}"),
        Err(Error::InvalidInput { name, reason }) => println!("@@qs2\t{name}: {reason}"),
        Err(other) => println!("@@qs2\t{other:?}"),
    }
}

#[test]
fn print_cases() {
    println!("@@cv_to_kv\t{:?}", cv_to_kv(10.0_f64));
    println!("@@kv_to_cv\t{:?}", kv_to_cv(10.0_f64));
    println!("@@k_to_kv\t{:?}", k_to_kv(2.0_f64, 0.05));
    println!("@@kv_to_k\t{:?}", kv_to_k(20.0_f64, 0.05));
    println!("@@k_to_cv\t{:?}", k_to_cv(2.0_f64, 0.05));
    println!("@@cv_to_k\t{:?}", cv_to_k(20.0_f64, 0.05));
    println!(
        "@@change_k_basis\t{:?}",
        change_k_basis(0.5_f64, 0.05, 0.10)
    );
    println!("@@pressure_drop\t{:?}", pressure_drop(0.5_f64, 1000.0, 2.0));
    println!(
        "@@k_from_pressure_drop\t{:?}",
        k_from_pressure_drop(1000.0_f64, 1000.0, 2.0)
    );
    println!("@@expansion_sudden\t{:?}", expansion_sudden(0.05_f64, 0.10));
    println!(
        "@@contraction_sudden\t{:?}",
        contraction_sudden(0.10_f64, 0.05)
    );
    println!(
        "@@contraction_rounded\t{:?}",
        contraction_rounded(0.10_f64, 0.05, 0.01)
    );
    println!(
        "@@contraction_conical\t{:?}",
        contraction_conical(0.10_f64, 0.05, 30.0, 0.02)
    );
    println!(
        "@@contraction_beveled\t{:?}",
        contraction_beveled(0.10_f64, 0.05, 0.02, 30.0)
    );
    println!(
        "@@diffuser_conical\t{:?}",
        diffuser_conical(0.05_f64, 0.10, 15.0, 0.02)
    );
    println!(
        "@@diffuser_curved\t{:?}",
        diffuser_curved(0.05_f64, 0.10, 0.2)
    );
    println!(
        "@@diffuser_pipe_reducer\t{:?}",
        diffuser_pipe_reducer(0.05_f64, 0.10, 0.2, 0.02, 0.02)
    );
    println!("@@entrance_sharp\t{:?}", entrance_sharp::<f64>());
    println!("@@entrance_rounded\t{:?}", entrance_rounded(0.05_f64, 0.01));
    println!("@@entrance_angled\t{:?}", entrance_angled(45.0_f64));
    println!(
        "@@entrance_beveled\t{:?}",
        entrance_beveled(0.05_f64, 0.01, 30.0)
    );
    println!(
        "@@entrance_beveled_orifice\t{:?}",
        entrance_beveled_orifice(0.10_f64, 0.05, 0.01, 30.0)
    );
    println!(
        "@@entrance_distance\t{:?}",
        entrance_distance(0.05_f64, 0.003)
    );
    println!("@@exit_normal\t{:?}", exit_normal::<f64>());
    println!(
        "@@bend_rounded\t{:?}",
        bend_rounded(0.05_f64, 0.1, 90.0, 0.02)
    );
    println!("@@bend_miter\t{:?}", bend_miter(90.0_f64));
    println!(
        "@@orifice_coefficient\t{:?}",
        orifice_coefficient(0.10_f64, 0.05, 100000.0, Taps::Corner)
    );
    println!(
        "@@orifice_expansibility\t{:?}",
        orifice_expansibility(0.10_f64, 0.05, 200000.0, 190000.0, 1.4)
    );
    println!(
        "@@orifice_pressure_loss\t{:?}",
        orifice_pressure_loss(0.10_f64, 0.05, 0.6, 5000.0)
    );
    println!(
        "@@orifice_loss_coefficient\t{:?}",
        orifice_loss_coefficient(0.10_f64, 0.05, 0.6)
    );
    println!(
        "@@orifice_quarter_circle_coefficient\t{:?}",
        orifice_quarter_circle_coefficient(0.10_f64, 0.05)
    );
    println!(
        "@@orifice_coefficient_from_loss\t{:?}",
        orifice_coefficient_from_loss(0.10_f64, 0.05, 10.0)
    );
    println!(
        "@@isa_1932_nozzle_coefficient\t{:?}",
        isa_1932_nozzle_coefficient(0.10_f64, 0.05, 100000.0)
    );
    println!(
        "@@long_radius_nozzle_coefficient\t{:?}",
        long_radius_nozzle_coefficient(0.10_f64, 0.05, 100000.0)
    );
    println!(
        "@@venturi_nozzle_coefficient\t{:?}",
        venturi_nozzle_coefficient(0.10_f64, 0.05)
    );
    println!(
        "@@nozzle_expansibility\t{:?}",
        nozzle_expansibility(0.10_f64, 0.05, 200000.0, 190000.0, 1.4)
    );
    println!(
        "@@mass_flow\t{:?}",
        mass_flow(
            Meter::Orifice(Taps::Corner),
            0.10_f64,
            0.05,
            5000.0,
            1000.0,
            0.001,
            1.0
        )
    );
    println!(
        "@@differential_pressure\t{:?}",
        differential_pressure(
            Meter::Orifice(Taps::Corner),
            0.10_f64,
            0.05,
            2.0,
            1000.0,
            0.001,
            1.0
        )
    );
    println!(
        "@@quick_start_error\t{:?}",
        expansion_sudden(0.10_f64, 0.05)
    );
}
