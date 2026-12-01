//! Writes the validation report: the fixture replay of every public function, as JSON.
//!
//! `cargo run --offline --locked --example validation_report -- docs/validation-report.json`
//!
//! One line for each function and type, in the order of the modules in `src/lib.rs`, f64
//! before f32. `worst` is the largest route O error in units of `eps * scale`. The replay
//! panics on a failed row, so a written report means that every row passed.

#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "the test helper is written for tests and panics on a failed row"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::{env, fs, io};

use ricemath_fluid_fittings::{
    Float, bend_miter, bend_rounded, change_k_basis, contraction_conical, contraction_rounded,
    contraction_sudden, cv_to_k, cv_to_kv, differential_pressure, diffuser_conical,
    entrance_angled, entrance_beveled, entrance_distance, entrance_rounded, entrance_sharp,
    exit_normal, expansion_sudden, isa_1932_nozzle_coefficient, k_from_pressure_drop, k_to_cv,
    k_to_kv, kv_to_cv, kv_to_k, long_radius_nozzle_coefficient, mass_flow, nozzle_expansibility,
    orifice_coefficient, orifice_expansibility, orifice_loss_coefficient, orifice_pressure_loss,
    pressure_drop, venturi_nozzle_coefficient,
};

/// One line of the report, with a fixed order of keys.
fn line(name: &str, kind: &str, report: &common::Report) -> String {
    let (rows, error_rows, x_rows) = report.counts();
    let worst = report.worst;
    format!(
        "  {{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"x_rows\": {x_rows}, \"worst\": {worst:.3e}}}"
    )
}

/// Replays one function in f64 and then in f32, with the closure of its test file.
macro_rules! entry {
    ($out:ident, $name:literal, $f:expr) => {
        $out.push(line($name, "f64", &common::replay::<f64, _>($name, $f)));
        $out.push(line($name, "f32", &common::replay::<f32, _>($name, $f)));
    };
}

/// The lines of the report: the modules `basis`, `bend`, `contraction`, `diffuser`,
/// `entrance` and `expansion`.
#[expect(
    clippy::indexing_slicing,
    reason = "the closures of the test files, the fixture row gives the arguments"
)]
fn fittings(out: &mut Vec<String>) {
    entry!(out, "change_k_basis", |a| change_k_basis(a[0], a[1], a[2]));
    entry!(out, "pressure_drop", |a| pressure_drop(a[0], a[1], a[2]));
    entry!(out, "k_from_pressure_drop", |a| k_from_pressure_drop(
        a[0], a[1], a[2]
    ));
    entry!(out, "bend_rounded", |a| bend_rounded(
        a[0], a[1], a[2], a[3]
    ));
    entry!(out, "bend_miter", |a| bend_miter(a[0]));
    entry!(out, "contraction_sudden", |a| contraction_sudden(
        a[0], a[1]
    ));
    entry!(out, "contraction_rounded", |a| contraction_rounded(
        a[0], a[1], a[2]
    ));
    entry!(out, "contraction_conical", |a| contraction_conical(
        a[0], a[1], a[2], a[3]
    ));
    entry!(out, "diffuser_conical", |a| diffuser_conical(
        a[0], a[1], a[2], a[3]
    ));
    entry!(out, "entrance_sharp", |_| Ok(entrance_sharp()));
    entry!(out, "entrance_rounded", |a| entrance_rounded(a[0], a[1]));
    entry!(out, "entrance_angled", |a| entrance_angled(a[0]));
    entry!(out, "entrance_beveled", |a| entrance_beveled(
        a[0], a[1], a[2]
    ));
    entry!(out, "entrance_distance", |a| entrance_distance(a[0], a[1]));
    entry!(out, "exit_normal", |_| Ok(exit_normal()));
    entry!(out, "expansion_sudden", |a| expansion_sudden(a[0], a[1]));
}

/// The lines of the report: the modules `flow`, `nozzle`, `orifice` and `valve`.
#[expect(
    clippy::indexing_slicing,
    reason = "the closures of the test files, the fixture row gives the arguments"
)]
fn meters_and_valves(out: &mut Vec<String>) {
    entry!(out, "mass_flow", |a| {
        let meter = common::meter(a[0].to_f64());
        mass_flow(meter, a[1], a[2], a[3], a[4], a[5], a[6])
    });
    entry!(out, "differential_pressure", |a| {
        let meter = common::meter(a[0].to_f64());
        differential_pressure(meter, a[1], a[2], a[3], a[4], a[5], a[6])
    });
    entry!(out, "isa_1932_nozzle_coefficient", |a| {
        isa_1932_nozzle_coefficient(a[0], a[1], a[2])
    });
    entry!(out, "long_radius_nozzle_coefficient", |a| {
        long_radius_nozzle_coefficient(a[0], a[1], a[2])
    });
    entry!(out, "venturi_nozzle_coefficient", |a| {
        venturi_nozzle_coefficient(a[0], a[1])
    });
    entry!(out, "nozzle_expansibility", |a| {
        nozzle_expansibility(a[0], a[1], a[2], a[3], a[4])
    });
    entry!(out, "orifice_coefficient", |a| {
        orifice_coefficient(a[0], a[1], a[2], common::taps(a[3].to_f64()))
    });
    entry!(out, "orifice_expansibility", |a| {
        orifice_expansibility(a[0], a[1], a[2], a[3], a[4])
    });
    entry!(out, "orifice_pressure_loss", |a| orifice_pressure_loss(
        a[0], a[1], a[2], a[3]
    ));
    entry!(out, "orifice_loss_coefficient", |a| {
        orifice_loss_coefficient(a[0], a[1], a[2])
    });
    entry!(out, "cv_to_kv", |a| cv_to_kv(a[0]));
    entry!(out, "kv_to_cv", |a| kv_to_cv(a[0]));
    entry!(out, "k_to_kv", |a| k_to_kv(a[0], a[1]));
    entry!(out, "kv_to_k", |a| kv_to_k(a[0], a[1]));
    entry!(out, "k_to_cv", |a| k_to_cv(a[0], a[1]));
    entry!(out, "cv_to_k", |a| cv_to_k(a[0], a[1]));
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "give the path of the report")
    })?;
    let mut out = Vec::new();
    fittings(&mut out);
    meters_and_valves(&mut out);
    fs::write(path, format!("[\n{}\n]\n", out.join(",\n")))
}
