//! Executable README and guide examples, with documentation and metadata checks.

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

#[test]
fn readme_quick_start_block_2() {
    use ricemath_fluid_fittings::{Error, expansion_sudden};
    let result = expansion_sudden(0.10_f64, 0.05);
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "d1", .. })
    ));
}

// Given the README, when read in order, then installation and the example precede the task links and the index.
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
            "## Install",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Sources",
            "## Numbers with an uncertainty (optional)",
            "## Release notes",
            "## Help",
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
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                    "missing {name}"
                );
            }
        }
    }
    let quick_start = readme
        .split_once("## Quick start\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(body, _)| body);
    let blocks: Vec<_> = quick_start
        .split("```rust\n")
        .skip(1)
        .filter_map(|rest| rest.split_once("```"))
        .map(|(body, _)| body.trim())
        .collect();
    assert_eq!(blocks.len(), 2);
    let source = include_str!("doc_examples.rs");
    for (block, test) in blocks
        .iter()
        .zip(["readme_quick_start_block_1", "readme_quick_start_block_2"])
    {
        let tested = source
            .split_once(&format!(
                "fn {test}() -> Result<(), ricemath_fluid_fittings::Error> {{\n"
            ))
            .or_else(|| source.split_once(&format!("fn {test}() {{\n")))
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(body, _)| body.trim());
        assert_eq!(
            Some(*block),
            tested,
            "README example must match its executable test"
        );
    }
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

// Given all task guides, when their Rust blocks are read, then each matches a runnable test.
#[test]
fn guide_examples_match_executable_tests() {
    let source = include_str!("doc_examples.rs");
    for (page, test) in [
        (
            "pipe-bend-loss-coefficients",
            "pipe_bend_loss_coefficients_block_1",
        ),
        (
            "iso-5167-orifice-and-nozzle-flow",
            "iso_5167_orifice_and_nozzle_flow_block_1",
        ),
        (
            "convert-valve-flow-coefficients",
            "convert_valve_flow_coefficients_block_1",
        ),
        (
            "pressure-drop-from-loss-coefficient",
            "pressure_drop_from_loss_coefficient_block_1",
        ),
        (
            "pipe-entrance-and-exit-loss-coefficients",
            "pipe_entrance_and_exit_loss_coefficients_block_1",
        ),
        (
            "expansion-and-contraction-loss-coefficients",
            "expansion_and_contraction_loss_coefficients_block_1",
        ),
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).expect("task guide must exist");
        assert_eq!(guide.matches("```rust\n").count(), 1, "{page}");
        let example = guide
            .split_once("```rust\n")
            .and_then(|(_, rest)| rest.split_once("```"))
            .map(|(body, _)| body.trim());
        let signature = format!("fn {test}()");
        let tested = source
            .split_once(&signature)
            .and_then(|(_, rest)| rest.split_once("{\n"))
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(body, _)| body.trim());
        assert_eq!(example, tested, "{page} must match its executable test");
    }
}

// Given the worked examples page, when checked, then every Rust example matches an executable test and its result.
#[test]
fn worked_examples_page_matches_executable_tests() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        eprintln!("docs/pages is absent in the unpacked crate; skipping page check");
        return;
    }
    let page_path = folder.join("examples.md");
    let page = std::fs::read_to_string(page_path).expect("worked examples page must exist");
    let source = include_str!("doc_examples.rs");
    let cases = [
        ("pipe expansion", "worked_example_expansion", "K = 0.5625"),
        (
            "pressure drop",
            "worked_example_pressure_drop",
            "Pressure drop = 1000 Pa",
        ),
        ("sharp pipe entrance", "worked_example_entrance", "K = 0.57"),
    ];
    assert!(page.starts_with("# Worked examples\n"));
    assert!(page.matches("```rust\n").count() >= cases.len());
    assert_eq!(page.matches("```python\n").count(), cases.len());
    for (heading, test, result) in cases {
        assert!(page.contains(&format!("## {heading}")), "{heading}");
        assert!(page.contains(result), "missing result {result}");
        let block = page
            .split_once(&format!("## {heading}"))
            .and_then(|(_, rest)| rest.split_once("```rust\n"))
            .and_then(|(_, rest)| rest.split_once("```"))
            .map(|(body, _)| body.trim());
        let signature = format!("fn {test}()");
        let tested = source
            .split_once(&signature)
            .and_then(|(_, rest)| rest.split_once("{\n"))
            .and_then(|(_, rest)| rest.split_once("\n}"))
            .map(|(body, _)| body.trim());
        assert_eq!(block, tested, "{heading} Rust block must match its test");
    }
}

// Given worked example inputs, when evaluated, then their displayed outputs are exact.
#[test]
fn worked_example_expansion() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, expansion_sudden};
    let small_diameter_m = 0.05_f64;
    let large_diameter_m = 0.10;
    let k = expansion_sudden(small_diameter_m, large_diameter_m)?;
    println!("K = {k}");
    assert_eq!(k, 0.5625);
    Ok::<(), Error>(())
}

#[test]
fn worked_example_pressure_drop() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, pressure_drop};
    let k = 0.5_f64;
    let density_kg_m3 = 1000.0;
    let velocity_m_s = 2.0;
    let dp_pa = pressure_drop(k, density_kg_m3, velocity_m_s)?;
    println!("Pressure drop = {dp_pa} Pa");
    assert_eq!(dp_pa, 1000.0);
    Ok::<(), Error>(())
}

#[test]
fn worked_example_entrance() {
    use ricemath_fluid_fittings::entrance_sharp;
    let k = entrance_sharp::<f64>();
    println!("K = {k}");
    assert_eq!(k, 0.57);
}

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn convert_valve_flow_coefficients_block_1() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, cv_to_k, k_to_cv};
    let cv = 10.0_f64; // US gal/min at 1 psi
    let diameter_m = 0.05; // pipe inner diameter, m
    let k = cv_to_k(cv, diameter_m)?;
    let recovered_cv = k_to_cv(k, diameter_m)?;
    println!("K = {k}; Cv = {recovered_cv}");
    assert!((recovered_cv - cv).abs() <= 16.0 * f64::EPSILON * cv);
    assert!(matches!(
        cv_to_k(0.0_f64, diameter_m),
        Err(Error::InvalidInput { .. })
    ));
    Ok::<(), Error>(())
}

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn pressure_drop_from_loss_coefficient_block_1() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, change_k_basis, k_from_pressure_drop, pressure_drop};
    let k = 0.5_f64; // dimensionless, referenced to the original pipe
    let density_kg_m3 = 1000.0;
    let velocity_m_s = 2.0;
    let dp_pa = pressure_drop(k, density_kg_m3, velocity_m_s)?;
    let recovered_k = k_from_pressure_drop(dp_pa, density_kg_m3, velocity_m_s)?;
    let new_k = change_k_basis(k, 0.05, 0.10)?; // old and new diameters, m
    println!("Pressure drop = {dp_pa} Pa; K = {recovered_k}; new basis K = {new_k}");
    assert_eq!(recovered_k, k);
    assert_eq!(pressure_drop(k, density_kg_m3, 0.0), Ok(0.0));
    assert!(matches!(
        k_from_pressure_drop(dp_pa, density_kg_m3, 0.0),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    Ok::<(), Error>(())
}

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn pipe_entrance_and_exit_loss_coefficients_block_1() -> Result<(), ricemath_fluid_fittings::Error>
{
    use ricemath_fluid_fittings::{Error, entrance_rounded, exit_normal, pressure_drop};
    let pipe_diameter_m = 0.05_f64;
    let rounding_radius_m = 0.005;
    let inlet_k = entrance_rounded(pipe_diameter_m, rounding_radius_m)?;
    let outlet_k = exit_normal::<f64>();
    let total_dp_pa = pressure_drop(inlet_k + outlet_k, 1000.0, 2.0)?; // kg/m³, m/s
    println!("Entrance K = {inlet_k}; exit K = {outlet_k}; loss = {total_dp_pa} Pa");
    assert!(inlet_k.is_finite() && inlet_k > 0.0);
    assert!(matches!(
        entrance_rounded(pipe_diameter_m, -rounding_radius_m),
        Err(Error::InvalidInput { name: "rc", .. })
    ));
    Ok::<(), Error>(())
}

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn expansion_and_contraction_loss_coefficients_block_1()
-> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, contraction_sudden, diffuser_conical, expansion_sudden};
    let small_m = 0.05_f64;
    let large_m = 0.10;
    let expansion_k = expansion_sudden(small_m, large_m)?;
    let contraction_k = contraction_sudden(large_m, small_m)?;
    let diffuser_k = diffuser_conical(small_m, large_m, 20.0, 0.02)?;
    // Full cone angle in degrees; dimensionless Darcy friction factor supplied by caller.
    println!(
        "Expansion K = {expansion_k}; contraction K = {contraction_k}; diffuser K = {diffuser_k}"
    );
    assert!(contraction_k.is_finite() && diffuser_k.is_finite());
    assert_eq!(expansion_sudden(small_m, small_m), Ok(0.0));
    assert!(matches!(
        expansion_sudden(large_m, small_m),
        Err(Error::InvalidInput { name: "d1", .. })
    ));
    Ok::<(), Error>(())
}

// Given README task links, when indexed, then every task has a guide and a question mapping.
#[test]
fn guide_index_covers_readme_tasks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = include_str!("../README.md");
    let index =
        std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index must exist");
    let (_, questions) = index
        .split_once("## Which function do I need?")
        .expect("guide index must map questions to pages");
    for link in readme
        .split("](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/")
        .skip(1)
    {
        let (target, _) = link.split_once(')').expect("closed task link");
        assert!(root.join("docs/guide").join(target).is_file(), "{target}");
        if target == "index.md" {
            continue;
        }
        assert!(index.contains(&format!("]({target})")), "index: {target}");
        assert!(
            questions.contains(&format!("]({target})")),
            "question: {target}"
        );
    }
}

// Given README and guide links, when resolved relative to each page, then all stay in the repo and exist.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guide directory") {
        let path = entry.expect("guide entry").path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).expect("documentation page");
        for link in text.split("](").skip(1) {
            let (target, _) = link.split_once(')').expect("closed Markdown link");
            let path = target.split('#').next().expect("link path");
            if !page.ends_with("README.md") && path.starts_with("https://") {
                continue;
            }
            if page.ends_with("README.md") {
                if path.is_empty() {
                    continue;
                }
                let local = path
                    .strip_prefix("https://github.com/ricemath/ricemath-fluid-fittings/blob/main/")
                    .unwrap_or_else(|| {
                        assert!(path.starts_with("https://"), "relative link: {target}");
                        ""
                    });
                assert!(
                    local.is_empty() || root.join(local).exists(),
                    "missing file: {target}"
                );
                continue;
            }
            let resolved = page
                .parent()
                .expect("page directory")
                .join(path)
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {target}: {error}", page.display()));
            assert!(
                resolved.starts_with(root),
                "link leaves repository: {target}"
            );
        }
    }
}

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn pipe_bend_loss_coefficients_block_1() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, bend_miter, bend_rounded, pressure_drop};
    let diameter_m = 0.10_f64;
    let bend_radius_m = 0.15;
    let bend_angle_deg = 90.0;
    let darcy_factor = 0.02;
    let rounded_k = bend_rounded(diameter_m, bend_radius_m, bend_angle_deg, darcy_factor)?;
    let miter_k = bend_miter(bend_angle_deg)?;
    let dp_pa = pressure_drop(rounded_k, 1000.0, 2.0)?; // kg/m³, m/s
    println!("Rounded K = {rounded_k}; miter K = {miter_k}; elbow loss = {dp_pa} Pa");
    assert!(rounded_k.is_finite() && rounded_k > 0.0);
    assert!(miter_k.is_finite() && miter_k > 0.0);
    assert!(matches!(
        bend_miter(0.0_f64),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    Ok::<(), Error>(())
}

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn iso_5167_orifice_and_nozzle_flow_block_1() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, Meter, Taps, differential_pressure, mass_flow};
    let pipe_diameter_m = 0.10_f64;
    let bore_diameter_m = 0.05;
    let dp_pa = 1000.0;
    let density_kg_m3 = 1000.0;
    let viscosity_pa_s = 0.001;
    let epsilon = 1.0; // incompressible liquid
    for meter in [Meter::Orifice(Taps::Corner), Meter::Orifice(Taps::Flange)] {
        let qm = mass_flow(
            meter,
            pipe_diameter_m,
            bore_diameter_m,
            dp_pa,
            density_kg_m3,
            viscosity_pa_s,
            epsilon,
        )?;
        let recovered_dp = differential_pressure(
            meter,
            pipe_diameter_m,
            bore_diameter_m,
            qm,
            density_kg_m3,
            viscosity_pa_s,
            epsilon,
        )?;
        println!("Mass flow = {qm} kg/s; differential pressure = {recovered_dp} Pa");
        assert!(qm.is_finite() && qm > 0.0);
        assert!((recovered_dp - dp_pa).abs() <= 128.0 * f64::EPSILON * dp_pa);
    }
    assert!(matches!(
        mass_flow(
            Meter::Orifice(Taps::Corner),
            pipe_diameter_m,
            pipe_diameter_m,
            dp_pa,
            density_kg_m3,
            viscosity_pa_s,
            epsilon
        ),
        Err(Error::InvalidInput { name: "d_o", .. })
    ));
    Ok::<(), Error>(())
}

// Given a README example call, when parsed, then it runs the function with the printed arguments.
fn run_readme_call(call: &str) -> String {
    use ricemath_fluid_fittings::*;
    let (head, rest) = call.split_once('(').expect("call has arguments");
    let name = head.split("::").next().expect("function name");
    let inner = rest.strip_suffix(')').expect("closed call");
    let args: Vec<&str> = inner
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect();
    let f = |i: usize| -> f64 {
        args[i]
            .trim_end_matches("_f64")
            .parse()
            .expect("number argument")
    };
    match name {
        "cv_to_kv" => format!("{:?}", cv_to_kv(f(0))),
        "kv_to_cv" => format!("{:?}", kv_to_cv(f(0))),
        "k_to_kv" => format!("{:?}", k_to_kv(f(0), f(1))),
        "kv_to_k" => format!("{:?}", kv_to_k(f(0), f(1))),
        "k_to_cv" => format!("{:?}", k_to_cv(f(0), f(1))),
        "cv_to_k" => format!("{:?}", cv_to_k(f(0), f(1))),
        "change_k_basis" => format!("{:?}", change_k_basis(f(0), f(1), f(2))),
        "pressure_drop" => format!("{:?}", pressure_drop(f(0), f(1), f(2))),
        "k_from_pressure_drop" => format!("{:?}", k_from_pressure_drop(f(0), f(1), f(2))),
        "expansion_sudden" => format!("{:?}", expansion_sudden(f(0), f(1))),
        "contraction_sudden" => format!("{:?}", contraction_sudden(f(0), f(1))),
        "contraction_rounded" => format!("{:?}", contraction_rounded(f(0), f(1), f(2))),
        "contraction_conical" => format!("{:?}", contraction_conical(f(0), f(1), f(2), f(3))),
        "contraction_beveled" => format!("{:?}", contraction_beveled(f(0), f(1), f(2), f(3))),
        "diffuser_conical" => format!("{:?}", diffuser_conical(f(0), f(1), f(2), f(3))),
        "diffuser_curved" => format!("{:?}", diffuser_curved(f(0), f(1), f(2))),
        "diffuser_pipe_reducer" => {
            format!("{:?}", diffuser_pipe_reducer(f(0), f(1), f(2), f(3), f(4)))
        }
        "entrance_sharp" => format!("{:?}", entrance_sharp::<f64>()),
        "entrance_rounded" => format!("{:?}", entrance_rounded(f(0), f(1))),
        "entrance_angled" => format!("{:?}", entrance_angled(f(0))),
        "entrance_beveled" => format!("{:?}", entrance_beveled(f(0), f(1), f(2))),
        "entrance_beveled_orifice" => {
            format!("{:?}", entrance_beveled_orifice(f(0), f(1), f(2), f(3)))
        }
        "entrance_distance" => format!("{:?}", entrance_distance(f(0), f(1))),
        "exit_normal" => format!("{:?}", exit_normal::<f64>()),
        "bend_rounded" => format!("{:?}", bend_rounded(f(0), f(1), f(2), f(3))),
        "bend_miter" => format!("{:?}", bend_miter(f(0))),
        other => run_readme_meter_call(other, &args),
    }
}

// Given a README meter call, when parsed, then it runs the function with the printed arguments.
fn run_readme_meter_call(name: &str, args: &[&str]) -> String {
    use ricemath_fluid_fittings::*;
    let f = |i: usize| -> f64 {
        args[i]
            .trim_end_matches("_f64")
            .parse()
            .expect("number argument")
    };
    let t = |i: usize| match args[i] {
        "Taps::Corner" => Taps::Corner,
        "Taps::Flange" => Taps::Flange,
        "Taps::DAndHalfD" => Taps::DAndHalfD,
        other => panic!("unknown taps {other}"),
    };
    let m = |i: usize| match args[i] {
        "Meter::Orifice(Taps::Corner)" => Meter::Orifice(Taps::Corner),
        "Meter::Isa1932Nozzle" => Meter::Isa1932Nozzle,
        "Meter::LongRadiusNozzle" => Meter::LongRadiusNozzle,
        "Meter::VenturiNozzle" => Meter::VenturiNozzle,
        other => panic!("unknown meter {other}"),
    };
    match name {
        "orifice_coefficient" => format!("{:?}", orifice_coefficient(f(0), f(1), f(2), t(3))),
        "orifice_expansibility" => {
            format!("{:?}", orifice_expansibility(f(0), f(1), f(2), f(3), f(4)))
        }
        "orifice_pressure_loss" => format!("{:?}", orifice_pressure_loss(f(0), f(1), f(2), f(3))),
        "orifice_loss_coefficient" => format!("{:?}", orifice_loss_coefficient(f(0), f(1), f(2))),
        "orifice_quarter_circle_coefficient" => {
            format!("{:?}", orifice_quarter_circle_coefficient(f(0), f(1)))
        }
        "orifice_coefficient_from_loss" => {
            format!("{:?}", orifice_coefficient_from_loss(f(0), f(1), f(2)))
        }
        "isa_1932_nozzle_coefficient" => {
            format!("{:?}", isa_1932_nozzle_coefficient(f(0), f(1), f(2)))
        }
        "long_radius_nozzle_coefficient" => {
            format!("{:?}", long_radius_nozzle_coefficient(f(0), f(1), f(2)))
        }
        "venturi_nozzle_coefficient" => format!("{:?}", venturi_nozzle_coefficient(f(0), f(1))),
        "nozzle_expansibility" => {
            format!("{:?}", nozzle_expansibility(f(0), f(1), f(2), f(3), f(4)))
        }
        "mass_flow" => format!("{:?}", mass_flow(m(0), f(1), f(2), f(3), f(4), f(5), f(6))),
        "differential_pressure" => format!(
            "{:?}",
            differential_pressure(m(0), f(1), f(2), f(3), f(4), f(5), f(6))
        ),
        other => panic!("unknown function {other}"),
    }
}

fn readme_example_calls() -> Vec<(String, String, String)> {
    let readme = include_str!("../README.md");
    let lines: Vec<&str> = readme.lines().collect();
    let mut section = String::new();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if let Some(name) = line.strip_prefix("### `") {
            section = name.trim_end_matches('`').to_string();
        }
        let trimmed = line.trim();
        if let Some(call) = trimmed
            .strip_prefix("println!(\"{:?}\", ")
            .and_then(|c| c.strip_suffix(");"))
        {
            assert_eq!(lines[i + 1].trim(), "```");
            assert_eq!(lines[i + 3].trim(), "```text");
            found.push((
                section.clone(),
                call.to_string(),
                lines[i + 4].trim().to_string(),
            ));
        }
    }
    found
}

// Given each function section of the README, when its example call runs, then it prints the block after it.
#[test]
fn readme_function_examples_print_the_shown_result() {
    let found = readme_example_calls();
    assert_eq!(found.len(), 38);
    for (section, call, shown) in found {
        assert!(call.starts_with(&section), "{section}: {call}");
        assert_eq!(run_readme_call(&call), shown, "{call}");
    }
}
