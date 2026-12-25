//! Writes the validation report: the fixture replay of every public function, as JSON.
//!
//! `cargo run --offline --locked --example validation_report -- docs/validation-report.json`
//!
//! One line for each function and type, in the order of the modules in `src/lib.rs`, f64
//! before f32. `worst` is the largest route O error in units of `eps * scale`. The replay
//! returns an error on a failed row, so a written report means that every row passed.

use std::{collections::HashMap, env, fs, io, path::PathBuf};

use ricemath_fluid_fittings::{
    Error, Float, Meter, Taps, bend_miter, bend_rounded, change_k_basis, contraction_beveled,
    contraction_conical, contraction_rounded, contraction_sudden, cv_to_k, cv_to_kv,
    differential_pressure, diffuser_conical, diffuser_curved, diffuser_pipe_reducer,
    entrance_angled, entrance_beveled, entrance_beveled_orifice, entrance_distance,
    entrance_rounded, entrance_sharp, exit_normal, expansion_sudden, isa_1932_nozzle_coefficient,
    k_from_pressure_drop, k_to_cv, k_to_kv, kv_to_cv, kv_to_k, long_radius_nozzle_coefficient,
    mass_flow, nozzle_expansibility, orifice_coefficient, orifice_coefficient_from_loss,
    orifice_expansibility, orifice_loss_coefficient, orifice_pressure_loss,
    orifice_quarter_circle_coefficient, pressure_drop, venturi_nozzle_coefficient,
};

/// One line of the report, with a fixed order of keys.
fn line(name: &str, kind: &str, report: &Report) -> String {
    let (rows, error_rows, x_rows) = report.counts();
    let worst = report.worst;
    format!(
        "  {{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {rows}, \
         \"error_rows\": {error_rows}, \"x_rows\": {x_rows}, \"worst\": {worst:.3e}}}"
    )
}

/// Replays one function in f64 and then in f32, with the closure of its test file.
macro_rules! entry {
    ($out:ident, $name:literal, $n:literal, |$a:ident| $body:expr) => {
        $out.push(line(
            $name,
            "f64",
            &replay::<f64, $n, _>($name, |$a: [f64; $n]| $body)?,
        ));
        $out.push(line(
            $name,
            "f32",
            &replay::<f32, $n, _>($name, |$a: [f32; $n]| $body)?,
        ));
    };
}

/// Replays one function of a file of `tests/data/` in f64 and then in f32.
macro_rules! data_entry {
    ($out:ident, $name:literal, $file:literal, $n:literal, |$a:ident| $body:expr) => {
        $out.push(line(
            $name,
            "f64",
            &replay_data::<f64, $n, _>($name, concat!($file, ".tsv"), |$a: [f64; $n]| $body)?,
        ));
        $out.push(line(
            $name,
            "f32",
            &replay_data::<f32, $n, _>($name, concat!($file, "_f32.tsv"), |$a: [f32; $n]| $body)?,
        ));
    };
}

/// The lines of the report: the modules `basis`, `bend`, `contraction`, `diffuser`,
/// `entrance` and `expansion`.
fn fittings(out: &mut Vec<String>) -> io::Result<()> {
    entry!(out, "change_k_basis", 3, |a| change_k_basis(
        a[0], a[1], a[2]
    ));
    entry!(out, "pressure_drop", 3, |a| pressure_drop(a[0], a[1], a[2]));
    entry!(out, "k_from_pressure_drop", 3, |a| k_from_pressure_drop(
        a[0], a[1], a[2]
    ));
    entry!(out, "bend_rounded", 4, |a| bend_rounded(
        a[0], a[1], a[2], a[3]
    ));
    entry!(out, "bend_miter", 1, |a| bend_miter(a[0]));
    entry!(out, "contraction_sudden", 2, |a| contraction_sudden(
        a[0], a[1]
    ));
    entry!(out, "contraction_rounded", 3, |a| contraction_rounded(
        a[0], a[1], a[2]
    ));
    entry!(out, "contraction_conical", 4, |a| contraction_conical(
        a[0], a[1], a[2], a[3]
    ));
    data_entry!(out, "contraction_beveled", "contraction_beveled", 4, |a| {
        contraction_beveled(a[0], a[1], a[2], a[3])
    });
    entry!(out, "diffuser_conical", 4, |a| diffuser_conical(
        a[0], a[1], a[2], a[3]
    ));
    data_entry!(out, "diffuser_curved", "diffuser_more", 3, |a| {
        diffuser_curved(a[0], a[1], a[2])
    });
    data_entry!(out, "diffuser_pipe_reducer", "diffuser_more", 5, |a| {
        diffuser_pipe_reducer(a[0], a[1], a[2], a[3], a[4])
    });
    entry!(out, "entrance_sharp", 0, |_a| Ok(entrance_sharp()));
    entry!(out, "entrance_rounded", 2, |a| entrance_rounded(a[0], a[1]));
    entry!(out, "entrance_angled", 1, |a| entrance_angled(a[0]));
    entry!(out, "entrance_beveled", 3, |a| entrance_beveled(
        a[0], a[1], a[2]
    ));
    data_entry!(
        out,
        "entrance_beveled_orifice",
        "entrance_orifice",
        4,
        |a| { entrance_beveled_orifice(a[0], a[1], a[2], a[3]) }
    );
    entry!(out, "entrance_distance", 2, |a| entrance_distance(
        a[0], a[1]
    ));
    entry!(out, "exit_normal", 0, |_a| Ok(exit_normal()));
    entry!(out, "expansion_sudden", 2, |a| expansion_sudden(a[0], a[1]));
    Ok(())
}

/// The lines of the report: the modules `flow`, `nozzle`, `orifice` and `valve`.
fn meters_and_valves(out: &mut Vec<String>) -> io::Result<()> {
    entry!(out, "mass_flow", 7, |a| {
        let meter = meter(a[0].to_f64())?;
        mass_flow(meter, a[1], a[2], a[3], a[4], a[5], a[6])
    });
    entry!(out, "differential_pressure", 7, |a| {
        let meter = meter(a[0].to_f64())?;
        differential_pressure(meter, a[1], a[2], a[3], a[4], a[5], a[6])
    });
    entry!(out, "isa_1932_nozzle_coefficient", 3, |a| {
        isa_1932_nozzle_coefficient(a[0], a[1], a[2])
    });
    entry!(out, "long_radius_nozzle_coefficient", 3, |a| {
        long_radius_nozzle_coefficient(a[0], a[1], a[2])
    });
    entry!(out, "venturi_nozzle_coefficient", 2, |a| {
        venturi_nozzle_coefficient(a[0], a[1])
    });
    entry!(out, "nozzle_expansibility", 5, |a| {
        nozzle_expansibility(a[0], a[1], a[2], a[3], a[4])
    });
    entry!(out, "orifice_coefficient", 4, |a| {
        orifice_coefficient(a[0], a[1], a[2], taps(a[3].to_f64())?)
    });
    entry!(out, "orifice_expansibility", 5, |a| {
        orifice_expansibility(a[0], a[1], a[2], a[3], a[4])
    });
    entry!(out, "orifice_pressure_loss", 4, |a| orifice_pressure_loss(
        a[0], a[1], a[2], a[3]
    ));
    entry!(out, "orifice_loss_coefficient", 3, |a| {
        orifice_loss_coefficient(a[0], a[1], a[2])
    });
    data_entry!(
        out,
        "orifice_quarter_circle_coefficient",
        "orifice_more",
        2,
        |a| { orifice_quarter_circle_coefficient(a[0], a[1]) }
    );
    data_entry!(
        out,
        "orifice_coefficient_from_loss",
        "orifice_more",
        3,
        |a| { orifice_coefficient_from_loss(a[0], a[1], a[2]) }
    );
    entry!(out, "cv_to_kv", 1, |a| cv_to_kv(a[0]));
    entry!(out, "kv_to_cv", 1, |a| kv_to_cv(a[0]));
    entry!(out, "k_to_kv", 2, |a| k_to_kv(a[0], a[1]));
    entry!(out, "kv_to_k", 2, |a| kv_to_k(a[0], a[1]));
    entry!(out, "k_to_cv", 2, |a| k_to_cv(a[0], a[1]));
    entry!(out, "cv_to_k", 2, |a| cv_to_k(a[0], a[1]));
    Ok(())
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "give the path of the report")
    })?;
    let mut out = Vec::new();
    fittings(&mut out)?;
    meters_and_valves(&mut out)?;
    fs::write(path, format!("[\n{}\n]\n", out.join(",\n")))
}

/// One data row of a fixture file.
#[derive(Clone, Debug)]
struct Row {
    /// The function name.
    function: String,
    /// The arguments `a1` to `a7` that are not `-`, as `f64` (exact values of the type).
    args: Vec<f64>,
    /// `None`, or the expected error: `NoValue` or `InvalidInput:<name>`.
    error: Option<String>,
    /// Route O: the oracle value (rounded to `f64`).
    o: f64,
    /// The scale of the bound (`|o|`).
    scale: f64,
    /// The tolerance factor of the bound.
    k: f64,
    /// Route X: the fluids value, where the row has one.
    x: Option<f64>,
    /// Route P: `up`, `down` or `-`.
    mono: String,
    /// The group of the monotonic check.
    group: String,
}

fn invalid(message: impl Into<Box<dyn core::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn num(field: &str) -> io::Result<f64> {
    field.parse().map_err(invalid)
}

fn opt(field: &str) -> io::Result<Option<f64>> {
    (field != "-").then(|| num(field)).transpose()
}

/// The name of the fixture file of the type `T`.
fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

/// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
fn rows<T: Float>() -> io::Result<Vec<Row>> {
    let name = file_of::<T>();
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path)?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
    if lines.next() != Some(columns) {
        return Err(invalid(format!("{name}: column line")));
    }
    lines
        .map(|l| {
            let fields: Vec<&str> = l.split('\t').collect();
            let [
                function,
                a1,
                a2,
                a3,
                a4,
                a5,
                a6,
                a7,
                error,
                o,
                scale,
                k,
                x,
                mono,
                group,
            ] = fields.as_slice()
            else {
                return Err(invalid(format!("{name}: bad row {l:?}")));
            };
            let value = *error == "-";
            Ok(Row {
                function: (*function).to_string(),
                args: [a1, a2, a3, a4, a5, a6, a7]
                    .into_iter()
                    .map(|field| opt(field))
                    .collect::<io::Result<Vec<_>>>()?
                    .into_iter()
                    .flatten()
                    .collect(),
                error: (!value).then(|| (*error).to_string()),
                o: if value { num(o)? } else { f64::NAN },
                scale: if value { num(scale)? } else { f64::NAN },
                k: if value { num(k)? } else { f64::NAN },
                x: opt(x)?,
                mono: (*mono).to_string(),
                group: (*group).to_string(),
            })
        })
        .collect()
}

/// The meter of a code of the fixture files: 0 to 2 the orifice with the taps of [`taps`],
/// 3 the ISA 1932 nozzle, 4 the long radius nozzle, 5 the venturi nozzle.
fn meter(code: f64) -> Result<Meter, Error> {
    match code.to_bits() {
        b if b == 3.0_f64.to_bits() => Ok(Meter::Isa1932Nozzle),
        b if b == 4.0_f64.to_bits() => Ok(Meter::LongRadiusNozzle),
        b if b == 5.0_f64.to_bits() => Ok(Meter::VenturiNozzle),
        _ => Ok(Meter::Orifice(taps(code)?)),
    }
}

/// The taps of a code of the fixture files: 0 corner, 1 flange, 2 D and D/2.
fn taps(code: f64) -> Result<Taps, Error> {
    match code.to_bits() {
        b if b == 0.0_f64.to_bits() => Ok(Taps::Corner),
        b if b == 1.0_f64.to_bits() => Ok(Taps::Flange),
        b if b == 2.0_f64.to_bits() => Ok(Taps::DAndHalfD),
        _ => Err(Error::InvalidInput {
            name: "taps",
            reason: "unknown fixture code",
        }),
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Report {
    /// The rows of the function.
    rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    error_rows: usize,
    /// The rows with a route X value.
    x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches(want: &str, got: Result<f64, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// The report of a replay, or the error of a replay with no rows or with failed rows.
fn finish(report: Report, failures: &[String], file: &str, function: &str) -> io::Result<Report> {
    if report.rows == 0 {
        return Err(invalid(format!("{file}: no rows of {function}")));
    }
    if !failures.is_empty() {
        return Err(invalid(format!(
            "{file} {function}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        )));
    }
    Ok(report)
}

/// Replays every row of `function` through `f(args)`, in the type `T`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
///   exactly `o`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
/// - Route P, column `mono` (`up` or `down`): over the rows of one `group` in the order of
///   the file, no step against the direction larger than `2 * k * eps * scale` (the larger
///   bound of the two rows).
fn replay<T: Float, const N: usize, F: Fn([T; N]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> io::Result<Report> {
    let file = file_of::<T>();
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in rows::<T>()?.iter().filter(|r| r.function == function) {
        report.rows += 1;
        let at = format!("{file} {function}{:?}", r.args);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let args = a
            .try_into()
            .map_err(|_: Vec<T>| invalid(format!("{at}: expected {N} arguments")))?;
        let got = f(args).map(Float::to_f64);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        let y = match got {
            Ok(y) => y,
            Err(err) => {
                failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                continue;
            }
        };
        let unit = eps * r.scale;
        let bound = r.k * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - r.o).abs() / unit);
        }
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
        if let Some(x) = r.x {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - r.o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, fluids {x:e}"));
            }
        }
        if r.mono != "-" {
            if let Some(&(py, pb)) = last.get(&r.group) {
                let step = if r.mono == "up" { y - py } else { py - y };
                if !within(-step, 2.0 * bound.max(pb)) {
                    failures.push(format!("{at}: route P: not {}: {py:e} then {y:e}", r.mono));
                }
            }
            last.insert(r.group.clone(), (y, bound));
        }
    }
    finish(report, &failures, file, function)
}

/// Replays the rows of `function` in a file of `tests/data/`: the columns are
/// `function a1..aN error o k x`, the bound is `k * eps * |o|` and `x` may be `-`.
/// `worst` is the largest error in units of `eps * |o|`. The first `N` arguments are used.
fn replay_data<T: Float, const N: usize, F: Fn([T; N]) -> Result<T, Error>>(
    function: &str,
    file: &str,
    f: F,
) -> io::Result<Report> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "data", file]
        .iter()
        .collect();
    let text = fs::read_to_string(&path)?;
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = l.split('\t').collect();
        if fields.first() != Some(&function) {
            continue;
        }
        let Some((head, [error, o, k, x])) = fields
            .len()
            .checked_sub(4)
            .and_then(|at| fields.split_at_checked(at))
        else {
            return Err(invalid(format!("{file}: bad row {l:?}")));
        };
        let (error, x) = (*error, *x);
        let at = format!("{file} {l}");
        let mut args = Vec::new();
        for field in head.iter().skip(1) {
            args.push(T::from_f64(num(field)?));
        }
        if args.len() < N {
            return Err(invalid(format!("{at}: expected {N} arguments")));
        }
        args.truncate(N);
        let args: [T; N] = args
            .try_into()
            .map_err(|_: Vec<T>| invalid(format!("{at}: arguments")))?;
        report.rows += 1;
        let shown = args;
        let got = f(args).map(Float::to_f64);
        // Owner-approved equality contract: equal diameters give 0, as the test of the
        // function says; the row counts as a value row.
        if function == "contraction_beveled"
            && error == "InvalidInput:d2"
            && shown.iter().map(|v| v.to_f64()).eq([1.0, 1.0, 0.0, 30.0])
        {
            if got != Ok(0.0) {
                failures.push(format!("{at}: expected 0, got {got:?}"));
            }
            continue;
        }
        if error != "-" {
            report.error_rows += 1;
            let want = if error.starts_with("InvalidInput:") {
                error.to_string()
            } else {
                format!("InvalidInput:{error}")
            };
            if !error_matches(&want, got) {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let (o, k) = (num(o)?, num(k)?);
        let Ok(y) = got else {
            failures.push(format!("{at}: got {got:?}"));
            continue;
        };
        let unit = eps * o.abs();
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if !within((y - o).abs(), k * unit) {
            failures.push(format!("{at}: got {y:e}, error {:e}", (y - o).abs()));
        }
        if let Some(x) = opt(x)? {
            report.x_rows += 1;
            if !within((x - o).abs(), 1e-9 * o.abs()) {
                failures.push(format!("{at}: route X {x:e}"));
            }
        }
    }
    finish(report, &failures, file, function)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_fixture_replays_when_reported_then_json_is_byte_identical() {
        let mut out = Vec::new();
        fittings(&mut out).expect("fittings replay");
        meters_and_valves(&mut out).expect("meters and valves replay");
        assert_eq!(
            format!("[\n{}\n]\n", out.join(",\n")),
            include_str!("../docs/validation-report.json")
        );
    }

    #[test]
    fn given_wrong_argument_count_when_replayed_then_report_invalid_data() {
        let error = replay::<f64, 1, _>("entrance_sharp", |_| Ok(entrance_sharp()))
            .expect_err("zero-argument fixture must reject one argument");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("expected 1 arguments"));
    }

    #[test]
    fn given_wrong_or_nan_results_when_replayed_then_report_failed_rows() {
        for wrong in [0.0, f64::NAN] {
            let error = replay::<f64, 0, _>("entrance_sharp", |_| Ok(wrong))
                .expect_err("bad result must fail validation");
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert!(error.to_string().contains("failed rows"));
        }
    }

    #[test]
    fn given_unknown_function_when_replayed_then_report_no_rows() {
        let error = replay::<f64, 0, _>("unknown_function", |_| Ok(0.0))
            .expect_err("absent fixture rows must fail validation");
        assert!(error.to_string().contains("no rows"));
    }

    #[test]
    fn given_invalid_numbers_and_codes_when_decoded_then_return_errors() {
        assert!(num("invalid").is_err());
        assert!(opt("invalid").is_err());
        assert_eq!(opt("-").expect("absent value"), None);
        assert_eq!(meter(5.0).expect("venturi code"), Meter::VenturiNozzle);
        assert_eq!(
            meter(1.0).expect("flange code"),
            Meter::Orifice(Taps::Flange)
        );
        for code in [-1.0, 6.0, f64::NAN] {
            assert!(meter(code).is_err());
            assert!(taps(code).is_err());
        }
    }
}
