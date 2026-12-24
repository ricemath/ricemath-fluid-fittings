//! The guide page for numbers with an uncertainty: its Rust examples are run and their output is compared.

use ricemath_fluid_fittings::basis::{change_k_basis_u, pressure_drop_u};
use ricemath_fluid_fittings::change_k_basis;
use ricemath_fluid_fittings::pressure_drop;
use ricemath_fluid_fittings::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const README: &str = include_str!("../README.md");
const FUNCTIONS: &str = include_str!("../docs/pages/functions.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

fn text_block_after(text: &str, marker: &str) -> String {
    let rest = text.split_once(marker).map_or("", |(_, r)| r);
    let rest = rest.split_once("```text\n").map_or("", |(_, r)| r);
    rest.split_once("```").map_or("", |(b, _)| b).to_string()
}

// Given the worked example on the page, when the gate runs it, then its output equals the text on the page.
#[test]
fn worked_example_output_equals_the_page() -> Result<(), Box<dyn core::error::Error>> {
    let plain = change_k_basis(0.5_f64, 0.025, 0.05)?;
    let k1 = Measured::new(0.5_f64, 0.05)?;
    let d1 = Measured::new(0.025, 0.0005)?;
    let r = change_k_basis_u(k1, d1, Measured::exact(0.05))?;
    let out = format!(
        "plain = {plain}\nU = {}\nequal = {}\nstd_dev = {:.4}\n",
        r.value,
        plain.to_bits() == r.value.to_bits(),
        r.std_dev
    );
    assert_eq!(
        out,
        text_block_after(PAGE, "Rust, plain call and uncertain call")
    );
    Ok(())
}

// Given the warning example on the page, when the gate runs it, then its output equals the text on the page.
#[test]
fn warning_example_output_equals_the_page() -> Result<(), Box<dyn core::error::Error>> {
    let w = pressure_drop_u(
        Measured::exact(0.5_f64),
        Measured::new(1.0, 0.6)?,
        Measured::exact(2.0),
    )?;
    assert_eq!(
        format!("{w}\n"),
        text_block_after(PAGE, "In Rust the warning is in the result")
    );
    Ok(())
}

// Given the README example, when the gate runs it, then the uncertain value has the bits of the plain value.
#[test]
fn readme_example_has_the_plain_bits() -> Result<(), Box<dyn core::error::Error>> {
    let plain = pressure_drop(0.5_f64, 1000.0, 2.0)?;
    let r = pressure_drop_u(
        Measured::new(0.5_f64, 0.05)?,
        Measured::exact(1000.0),
        Measured::exact(2.0),
    )?;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!((r.std_dev - 100.0).abs() < 1e-9);
    Ok(())
}

// Given the page, when read in order, then the plain call section is second and the page has the later sections.
#[test]
fn page_section_order() {
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    for h in [
        "## A warning",
        "## An output that is unavailable",
        "## Correlated inputs",
        "## The method is first order",
    ] {
        assert!(heads.contains(&h), "missing {h}");
    }
    assert!(PAGE.contains("The inputs count as independent"));
}

// Given README.md, when a reader looks for the plain call, then it comes before the uncertain section.
#[test]
fn readme_plain_call_comes_first() {
    let plain = README.find("## Quick start").unwrap_or(usize::MAX);
    let later = README
        .find("## Numbers with an uncertainty (optional)")
        .unwrap_or(0);
    assert!(plain < later);
    assert!(!README[..later].contains("uncertain"));
    assert!(README.contains("numbers-with-an-uncertainty.md"));
}

// Given each function in scope, when functions.md is read, then it names the uncertain form of the function.
#[test]
fn every_scoped_function_has_an_uncertain_line() {
    let mut count = 0;
    for row in SCOPE.lines().filter(|l| l.starts_with("| `")) {
        let cols: Vec<&str> = row.split('|').map(str::trim).collect();
        let name = cols[1].trim_matches('`');
        if cols[2] != "in scope" || name.ends_with("_u") || name.ends_with("_propagate") {
            continue;
        }
        count += 1;
        assert!(
            FUNCTIONS.contains(&format!("- `{name}_u(")),
            "no uncertain line for {name}"
        );
    }
    assert!(count >= 30);
    assert!(FUNCTIONS.contains("numbers-with-an-uncertainty.md"));
}
