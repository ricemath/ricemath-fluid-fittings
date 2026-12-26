//! Native results of every fixture row, one `R` line each, for the replay under Node.
//!
//! Line: `R`, type (`f64` or `f32`), function number, case (file and row), the arguments and the
//! results as 16 hex digits of `to_bits` (comma between values, `-` for none), the status and the
//! detail field (`-` for none), all separated by a tab. The last line is `END <count>`.
//! A row without an error must give a value, a row with an error the error of its column,
//! and a bad call is a failure (message on stderr, exit 1).
use core::fmt::Write as _;
use ricemath_fluid_fittings_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;
use std::process::ExitCode;

const FILES: [(&str, &str); 10] = [
    (
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
    ),
    (
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    ),
    (
        "contraction_beveled.tsv",
        include_str!("../../tests/data/contraction_beveled.tsv"),
    ),
    (
        "contraction_beveled_f32.tsv",
        include_str!("../../tests/data/contraction_beveled_f32.tsv"),
    ),
    (
        "diffuser_more.tsv",
        include_str!("../../tests/data/diffuser_more.tsv"),
    ),
    (
        "diffuser_more_f32.tsv",
        include_str!("../../tests/data/diffuser_more_f32.tsv"),
    ),
    (
        "entrance_orifice.tsv",
        include_str!("../../tests/data/entrance_orifice.tsv"),
    ),
    (
        "entrance_orifice_f32.tsv",
        include_str!("../../tests/data/entrance_orifice_f32.tsv"),
    ),
    (
        "orifice_more.tsv",
        include_str!("../../tests/data/orifice_more.tsv"),
    ),
    (
        "orifice_more_f32.tsv",
        include_str!("../../tests/data/orifice_more_f32.tsv"),
    ),
];

/// The list of withdrawn functions (name, TAB, reason; a name with `[meters]` is withdrawn for them only).
const WITHDRAWN: &str = include_str!("../../docs/withdrawn.txt");

/// The meter numbers of `Isa1932Nozzle`, `LongRadiusNozzle` and `VenturiNozzle`.
const WITHDRAWN_METERS: [f64; 3] = [3.0, 4.0, 5.0];

/// Tells whether docs/withdrawn.txt names the function (for the meter in `args`, if the entry has meters).
fn is_withdrawn(function: &str, args: &[f64]) -> bool {
    WITHDRAWN.lines().any(|line| {
        let entry = line.split('\t').next().unwrap_or("");
        match entry.split_once('[') {
            Some((name, _)) => {
                name == function && args.first().is_some_and(|m| WITHDRAWN_METERS.contains(m))
            }
            None => entry == function,
        }
    })
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for (i, v) in values.iter().enumerate() {
        let _ = write!(s, "{}{:016x}", if i == 0 { "" } else { "," }, v.to_bits());
    }
    s
}

/// The text of a C detail field.
fn field_text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Splits a row into the function number, the arguments and the error column.
fn parse_row<'a>(name: &str, line: &'a str, at: usize) -> Result<(u32, Vec<f64>, &'a str), String> {
    let f: Vec<&str> = line.split('\t').collect();
    let want = f
        .get(at)
        .copied()
        .ok_or_else(|| format!("{name}: short row {line:?}"))?;
    let function = f.first().copied().unwrap_or("");
    let number = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(function))
        .and_then(|p| u32::try_from(p).ok())
        .ok_or_else(|| format!("{name}: unknown function {function}"))?;
    let all = f
        .get(1..at)
        .unwrap_or(&[])
        .iter()
        .filter(|v| **v != "-")
        .map(|v| {
            v.parse::<f64>()
                .map_err(|e| format!("{name}: bad number {v:?}: {e}"))
        })
        .collect::<Result<Vec<f64>, String>>()?;
    Ok((number, all, want))
}

/// Replays one file; appends the lines to `out` and returns the row count.
/// The beveled equal-diameter row (1, 1, 0, 30) whose fixture column still says `InvalidInput:d2`.
/// Approved contract: it gives exactly zero, not the historical error. No other row is changed.
fn is_equality_row(name: &str, args: &[f64], want: &str) -> bool {
    name.starts_with("contraction_beveled")
        && args == [1.0, 1.0, 0.0, 30.0]
        && want == "InvalidInput:d2"
}

/// Fails unless there is a result and every result is an exact zero.
fn exact_zero<T: Copy + Into<f64>>(results: &[T], name: &str, count: usize) -> Result<(), String> {
    if !results.is_empty() && results.iter().all(|v| (*v).into().to_bits() == 0) {
        return Ok(());
    }
    Err(format!(
        "{name}: row {count}: equality row must give exact zero"
    ))
}

/// Checks a core fault against the fixture column; returns the status and the field text.
fn core_fault(
    fault: &ricemath_fluid_fittings_capi::Fault,
    name: &str,
    count: usize,
    want: &str,
) -> Result<(i32, String), String> {
    let d = fault.detail();
    let field = field_text(&d.field);
    // The column is `NoValue`, `InvalidInput:<name>` or (some files) the bare name.
    let ok = if want == "NoValue" {
        d.code & 255 == 2
    } else {
        d.code & 255 == 1 && field == want.strip_prefix("InvalidInput:").unwrap_or(want)
    };
    if !ok {
        return Err(format!(
            "{name}: row {count}: error {} {field}, wanted {want}",
            d.code
        ));
    }
    Ok((
        d.code,
        if field.is_empty() {
            "-".to_string()
        } else {
            field
        },
    ))
}

fn judge(
    outcome: &Result<(), Fault>,
    equality_row: bool,
    results: &[impl Copy + Into<f64>],
    name: &str,
    count: usize,
    want: &str,
) -> Result<(i32, String), String> {
    Ok(match outcome {
        Ok(()) if equality_row => {
            exact_zero(results, name, count)?;
            (0, "-".to_string())
        }
        Ok(()) if want == "-" => (0, "-".to_string()),
        Ok(()) => return Err(format!("{name}: row {count} gave a value, wanted {want}")),
        Err(Fault::BadCall(why)) => {
            return Err(format!("{name}: row {count}: bad call: {why}"));
        }
        Err(Fault::Uncertain(_)) => {
            return Err(format!("{name}: row {count}: unexpected uncertainty fault"));
        }
        Err(Fault::Core(fault)) => core_fault(fault, name, count, want)?,
    })
}

fn replay(name: &str, text: &str, out: &mut String) -> Result<usize, String> {
    let kind = if name.ends_with("_f32.tsv") {
        "f32"
    } else {
        "f64"
    };
    let mut error_at = None;
    let mut count = 0;
    for line in text.lines() {
        let header = line.strip_prefix("# ").unwrap_or(line);
        if header.starts_with("function\t") {
            error_at = header.split('\t').position(|c| c == "error");
            continue;
        }
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let at = error_at.ok_or_else(|| format!("{name}: no column line before a row"))?;
        let (number, all, want) = parse_row(name, line, at)?;
        // A row of a withdrawn function is not replayed (docs/WITHDRAWN.md).
        if is_withdrawn(line.split('\t').next().unwrap_or(""), &all) {
            continue;
        }
        // A file shared by functions of different arity pads its columns: the function takes
        // the leading values, as many as its count (the one count that is not a bad call).
        let mut results = Vec::new();
        let mut run = |args: &[f64]| {
            results.clear();
            if kind == "f32" {
                call::<f32>(number, args, &mut results)
            } else {
                call::<f64>(number, args, &mut results)
            }
        };
        let used = (0..=all.len())
            .rev()
            .find(|n| !matches!(run(all.get(..*n).unwrap_or(&[])), Err(Fault::BadCall(_))))
            .unwrap_or(all.len());
        let args = all.get(..used).unwrap_or(&[]).to_vec();
        let outcome = run(&args);
        count += 1;
        let equality_row = is_equality_row(name, &args, want);
        let (status, detail) = judge(&outcome, equality_row, &results, name, count, want)?;
        let _ = writeln!(
            out,
            "R\t{kind}\t{number}\t{name}:{count}\t{}\t{}\t{status}\t{detail}",
            hex(&args),
            hex(&results)
        );
    }
    Ok(count)
}

fn main() -> ExitCode {
    let mut out = String::new();
    let mut total = 0;
    for (name, text) in FILES {
        match replay(name, text, &mut out) {
            Ok(n) => total += n,
            Err(e) => {
                let _ = writeln!(std::io::stderr(), "{e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let _ = writeln!(out, "END {total}");
    if std::io::stdout().write_all(out.as_bytes()).is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
