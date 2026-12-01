//! Executable README examples and checks for its function index and package metadata.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, expansion_sudden, pressure_drop};
    let inlet_diameter_m = 0.05_f64;
    let outlet_diameter_m = 0.10;
    let density_kg_m3 = 1000.0;
    let inlet_velocity_m_s = 2.0;
    let k = expansion_sudden(inlet_diameter_m, outlet_diameter_m)?;
    let dp_pa = pressure_drop(k, density_kg_m3, inlet_velocity_m_s)?;
    assert!(dp_pa.is_finite() && dp_pa > 0.0);
    assert_eq!(expansion_sudden(0.05_f64, 0.05), Ok(0.0));
    Ok::<(), Error>(())
}

// Given the README, when read in order, then installation follows task links and precedes the index.
#[test]
fn readme_sections_and_root_function_index() {
    let readme = include_str!("../README.md");
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(
        headings,
        [
            "## What you can compute",
            "## Install and compute pressure drop",
            "## Function index",
            "## Errors and input rules",
            "## Accuracy and validation",
            "## Citations and licence",
        ]
    );
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let Some((module, rest)) = export.split_once("::") else {
            continue;
        };
        if matches!(module, "error" | "float" | "meter") {
            continue;
        }
        let Some((names, _)) = rest.split_once(';') else {
            continue;
        };
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if !name.is_empty() {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    assert_eq!(readme.matches("```rust\n").count(), 1);
    let example = readme
        .split_once("```rust\n")
        .and_then(|(_, rest)| rest.split_once("```"))
        .map(|(body, _)| body.trim());
    let tested = include_str!("doc_examples.rs")
        .split_once("-> Result<(), ricemath_fluid_fittings::Error> {\n")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(body, _)| body.trim());
    assert_eq!(
        example, tested,
        "README example must match its executable test"
    );
}

// Given package metadata, when checked for discovery limits, then descriptions and lists fit.
#[test]
fn package_and_repository_metadata_limits() {
    fn value<'a>(text: &'a str, key: &str) -> &'a str {
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{key} = ")))
            .unwrap_or("")
    }
    fn list_len(value: &str) -> usize {
        value
            .split(',')
            .filter(|item| !item.trim().is_empty())
            .count()
    }
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    assert_ne!(value(cargo, "description"), "");
    assert!(value(cargo, "description").trim_matches('"').len() <= 200);
    assert!((1..=5).contains(&list_len(value(cargo, "keywords"))));
    for category in value(cargo, "categories")
        .trim_matches(['[', ']'])
        .split(',')
    {
        assert!(["science", "mathematics", "no-std"].contains(&category.trim().trim_matches('"')));
    }
    assert_ne!(value(metadata, "description"), "");
    assert!(value(metadata, "description").trim_matches('"').len() <= 350);
    assert!((1..=20).contains(&list_len(value(metadata, "topics"))));
    assert!((10..=20).contains(&list_len(value(metadata, "search_phrases"))));
}

// Given four task guides, when their Rust blocks are read, then each matches a runnable test.
#[test]
fn guide_examples_match_executable_tests() {
    let source = include_str!("doc_examples.rs");
    for (page, test) in [
        ("convert-valve-flow-coefficients", "convert_valve_flow_coefficients_block_1"),
        ("pressure-drop-from-loss-coefficient", "pressure_drop_from_loss_coefficient_block_1"),
        ("pipe-entrance-and-exit-loss-coefficients", "pipe_entrance_and_exit_loss_coefficients_block_1"),
        ("expansion-and-contraction-loss-coefficients", "expansion_and_contraction_loss_coefficients_block_1"),
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).expect("task guide must exist");
        assert_eq!(guide.matches("```rust\n").count(), 1, "{page}");
        let example = guide.split_once("```rust\n")
            .and_then(|(_, rest)| rest.split_once("```"))
            .map(|(body, _)| body.trim());
        let signature = format!("fn {test}() -> Result<(), ricemath_fluid_fittings::Error> {{\n");
        let tested = source.split_once(&signature)
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(body, _)| body.trim());
        assert_eq!(example, tested, "{page} must match its executable test");
    }
}
