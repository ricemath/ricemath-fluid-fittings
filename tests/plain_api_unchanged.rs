//! Pins the plain API; new functions may be added without changing old pins.
//!
//! Regenerate deliberately from the repository root (review the diff):
//! `nice -n 10 cargo test --offline --locked -j 2 --test plain_api_unchanged emit_snapshot -- --ignored --nocapture | python3 tools/oracle/gen_plain_api.py`
//! The test reads sources and emits data to stdout; it never writes a file.
//! These are compatibility observations of the implementation, not accuracy oracles.

use ricemath_fluid_fittings as ff;
use std::{collections::BTreeMap, fs, io::Write, path::Path};

type Pins = BTreeMap<String, String>;
type TestResult = Result<(), Box<dyn core::error::Error>>;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn rust_sources(dir: &Path, pins: &mut Pins) -> TestResult {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_sources(&path, pins)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path)?;
            for (start, _) in source.match_indices("\npub fn ") {
                let declaration = source.get(start + 1..).ok_or("source offset")?;
                let signature = declaration.split('{').next().ok_or("signature")?;
                let name = signature
                    .trim_start_matches("pub fn ")
                    .split(['<', '('])
                    .next()
                    .ok_or("function name")?;
                pins.insert(format!("rust:{name}"), compact(signature));
            }
            if path.ends_with("float.rs") {
                let declaration = source.split("macro_rules!").next().ok_or("Float trait")?;
                for line in declaration.lines().map(str::trim) {
                    if let Some(rest) = line.strip_prefix("fn ") {
                        let name = rest.split('(').next().ok_or("trait method")?;
                        pins.insert(format!("rust:Float::{name}"), compact(line));
                    }
                }
            }
        }
    }
    Ok(())
}

fn signatures() -> Result<Pins, Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pins = Pins::new();
    rust_sources(&root.join("src"), &mut pins)?;
    let header = fs::read_to_string(root.join("capi/include/ricemath_fluidfittings.h"))?;
    for line in header.lines().map(str::trim) {
        if line.contains("rm_fluidfittings_") && line.ends_with(';') && line.contains('(') {
            let name = line
                .split("rm_fluidfittings_")
                .nth(1)
                .ok_or("C name")?
                .split('(')
                .next()
                .ok_or("C declaration")?;
            pins.insert(format!("c:rm_fluidfittings_{name}"), compact(line));
        }
    }
    assert!(!pins.is_empty());
    Ok(pins)
}

macro_rules! pin {
    ($pins:ident, $ty:ty, $point:expr, $name:ident($($arg:expr),*)) => {{
        let result: $ty = ff::$name($($arg),*)
            .map_err(|error| format!("{}: {error}", stringify!($name)))?;
        $pins.insert(format!("bits:{}:{}:{}", stringify!($name), stringify!($ty), $point),
            format!("{:x}", result.to_bits()));
    }};
}

macro_rules! helper {
    ($pins:ident, $ty:ty, $point:expr, $name:ident, $result:expr) => {{
        let result: $ty = $result;
        $pins.insert(
            format!(
                "bits:Float::{}:{}:{}",
                stringify!($name),
                stringify!($ty),
                $point
            ),
            format!("{:x}", result.to_bits()),
        );
    }};
}

macro_rules! observe {
    ($pins:ident, $ty:ty) => {{
        for point in [1_u16, 2, 3] {
            let s = <$ty>::from(point);
            let d: $ty = 0.1 + 0.01 * s;
            let small = d * (0.3 + 0.1 * s);
            let angle = 25.0 + 10.0 * s;
            helper!(
                $pins,
                $ty,
                point,
                from_f64,
                ff::Float::from_f64(f64::from(point))
            );
            helper!($pins, $ty, point, abs, ff::Float::abs(-s));
            helper!($pins, $ty, point, sqrt, ff::Float::sqrt(s));
            helper!($pins, $ty, point, exp, ff::Float::exp(s));
            helper!($pins, $ty, point, exp_m1, ff::Float::exp_m1(s));
            helper!($pins, $ty, point, ln, ff::Float::ln(s));
            helper!($pins, $ty, point, ln_1p, ff::Float::ln_1p(s));
            helper!($pins, $ty, point, powf, ff::Float::powf(s, 1.25));
            helper!($pins, $ty, point, sin, ff::Float::sin(s));
            helper!($pins, $ty, point, cos, ff::Float::cos(s));
            helper!($pins, $ty, point, tan, ff::Float::tan(s));
            $pins.insert(
                format!("bits:Float::to_f64:{}:{point}", stringify!($ty)),
                format!("{:x}", ff::Float::to_f64(s).to_bits()),
            );
            $pins.insert(
                format!("bits:Float::is_finite:{}:{point}", stringify!($ty)),
                ff::Float::is_finite(s).to_string(),
            );
            pin!($pins, $ty, point, k_to_cv(s, d));
            pin!($pins, $ty, point, cv_to_k(100.0 * s, d));
            pin!($pins, $ty, point, change_k_basis(s, d, small));
            pin!($pins, $ty, point, pressure_drop(s, 998.0, s));
            pin!(
                $pins,
                $ty,
                point,
                k_from_pressure_drop(1000.0 * s, 998.0, s)
            );
            pin!($pins, $ty, point, expansion_sudden(small, d));
            pin!($pins, $ty, point, entrance_rounded(d, d * 0.05 * s));
            pin!($pins, $ty, point, entrance_angled(angle));
            pin!($pins, $ty, point, entrance_beveled(d, d * 0.1 * s, angle));
            pin!(
                $pins,
                $ty,
                point,
                entrance_beveled_orifice(d, small, d * 0.1 * s, angle)
            );
            pin!($pins, $ty, point, entrance_distance(d, d * 0.01 * s));
            pin!($pins, $ty, point, contraction_sudden(d, small));
            pin!(
                $pins,
                $ty,
                point,
                contraction_rounded(d, small, small * 0.1 * s)
            );
            pin!(
                $pins,
                $ty,
                point,
                contraction_conical(d, small, angle, 0.02)
            );
            pin!(
                $pins,
                $ty,
                point,
                contraction_beveled(d, small, small * 0.1 * s, angle)
            );
            pin!($pins, $ty, point, diffuser_conical(small, d, angle, 0.02));
            pin!($pins, $ty, point, diffuser_curved(small, d, small * s));
            pin!(
                $pins,
                $ty,
                point,
                diffuser_pipe_reducer(small, d, d * s, 0.02, 0.025)
            );
            pin!($pins, $ty, point, bend_rounded(d, d * s, angle, 0.02));
            pin!($pins, $ty, point, bend_miter(angle));
            let taps = match point {
                1 => ff::Taps::Corner,
                2 => ff::Taps::Flange,
                _ => ff::Taps::DAndHalfD,
            };
            pin!(
                $pins,
                $ty,
                point,
                orifice_coefficient(d, small, 100_000.0 * s, taps)
            );
            pin!(
                $pins,
                $ty,
                point,
                orifice_expansibility(d, small, 200_000.0, 190_000.0 - 1000.0 * s, 1.4)
            );
            pin!(
                $pins,
                $ty,
                point,
                orifice_pressure_loss(d, small, 0.61, 1000.0 * s)
            );
            pin!($pins, $ty, point, orifice_loss_coefficient(d, small, 0.61));
            pin!(
                $pins,
                $ty,
                point,
                orifice_coefficient_from_loss(d, small, s)
            );
            pin!(
                $pins,
                $ty,
                point,
                nozzle_expansibility(d, small, 200_000.0, 190_000.0 - 1000.0 * s, 1.4)
            );
            pin!(
                $pins,
                $ty,
                point,
                mass_flow(
                    ff::Meter::Orifice(taps),
                    d,
                    small,
                    1000.0 * s,
                    998.0,
                    0.001,
                    0.99
                )
            );
            pin!(
                $pins,
                $ty,
                point,
                differential_pressure(ff::Meter::Orifice(taps), d, small, s, 998.0, 0.001, 0.99)
            );
            for (name, value) in [
                ("entrance_sharp", ff::entrance_sharp::<$ty>()),
                ("exit_normal", ff::exit_normal::<$ty>()),
            ] {
                $pins.insert(
                    format!("bits:{name}:{}:{point}", stringify!($ty)),
                    format!("{:x}", value.to_bits()),
                );
            }
        }
    }};
}

fn observations() -> Result<Pins, Box<dyn core::error::Error>> {
    let mut pins = signatures()?;
    observe!(pins, f64);
    observe!(pins, f32);
    Ok(pins)
}

fn compare(pinned: &Pins, current: &Pins) -> Result<(), String> {
    for (name, expected) in pinned {
        match current.get(name) {
            Some(actual) if actual == expected => (),
            actual => return Err(format!("{name}: pinned {expected}, observed {actual:?}")),
        }
    }
    Ok(())
}

#[test]
fn given_plain_api_when_compared_then_signatures_and_bits_are_unchanged() -> TestResult {
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt"))?;
    let mut pinned = Pins::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let (key, value) = line.split_once('\t').ok_or("malformed API pin")?;
        assert!(
            pinned.insert(key.to_owned(), value.to_owned()).is_none(),
            "duplicate {key}"
        );
    }
    assert!(!pinned.is_empty(), "missing API pins");
    for key in pinned.keys().filter(|key| key.starts_with("rust:")) {
        let name = key.strip_prefix("rust:").ok_or("Rust key")?;
        if name.ends_with("_batch") || name == "batch_kernel" {
            continue;
        }
        for precision in ["f64", "f32"] {
            for point in 1..=3 {
                assert!(
                    pinned.contains_key(&format!("bits:{name}:{precision}:{point}")),
                    "{name}: missing {precision} normal point {point}"
                );
            }
        }
    }
    compare(&pinned, &observations()?)?;
    Ok(())
}

#[test]
fn given_changed_or_missing_pin_when_compared_then_function_is_named() -> TestResult {
    let pinned = observations()?;
    for name in pinned.keys() {
        let mut changed = pinned.clone();
        changed.insert(name.clone(), "changed".into());
        assert!(compare(&pinned, &changed).is_err_and(|error| error.contains(name)));
        changed.remove(name);
        assert!(compare(&pinned, &changed).is_err_and(|error| error.contains(name)));
    }
    let mut added = pinned.clone();
    added.insert("rust:new_function".into(), "new".into());
    assert!(compare(&pinned, &added).is_ok());
    Ok(())
}

#[test]
fn given_scope_table_when_compared_then_every_public_function_is_classified() -> TestResult {
    let doc = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/uncertainty-scope.md"),
    )?;
    let mut generated = String::new();
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))? {
        generated.push_str(&fs::read_to_string(entry?.path())?);
    }
    for key in signatures()?.keys().filter(|key| key.starts_with("rust:")) {
        let name = key.strip_prefix("rust:").ok_or("Rust key")?;
        // The tool writes the f32 and ratio forms and their documentation from the plain function.
        if generated.contains(&format!("pub fn {name}<"))
            || generated.contains(&format!("pub fn {name}("))
        {
            continue;
        }
        let prefix = format!("| `{name}` |");
        let row = doc
            .lines()
            .find(|line| line.starts_with(&prefix))
            .ok_or_else(|| format!("missing scope row: {name}"))?;
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(
            matches!(cells.get(2), Some(&"in scope" | &"out of scope")),
            "{name}: classification"
        );
        assert!(
            cells.get(3).is_some_and(|cell| !cell.is_empty()),
            "{name}: limits or reason"
        );
    }
    Ok(())
}

#[test]
#[ignore = "stdout generator input; never writes compatibility data"]
fn emit_snapshot() -> TestResult {
    let mut out = std::io::stdout().lock();
    writeln!(out, "BEGIN PLAIN API")?;
    for (key, value) in observations()? {
        writeln!(out, "{key}\t{value}")?;
    }
    writeln!(out, "END PLAIN API")?;
    Ok(())
}

// not here: isa_1932_nozzle_coefficient: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: long_radius_nozzle_coefficient: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: venturi_nozzle_coefficient: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: orifice_quarter_circle_coefficient: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: cv_to_kv: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: kv_to_cv: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: k_to_kv: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: kv_to_k: withdrawn (docs/withdrawn.txt), no value is pinned
// not here: error_kind: C function that gives a code of an error, pinned as a C signature in tests/data/plain_api.txt
// not here: error_kind_name: C function that gives a text, pinned as a C signature in tests/data/plain_api.txt
// not here: version: C function that gives a text, pinned as a C signature in tests/data/plain_api.txt

#[test]
fn libm_version_is_exact() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .unwrap_or_default();
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("libm"));
    assert!(
        line.is_some_and(|l| l.contains("\"=0.2.16\"")),
        "libm must be pinned to =0.2.16: {line:?}"
    );
}
