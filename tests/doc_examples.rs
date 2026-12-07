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
            "## Factory progress",
            "## What you can compute",
            "## Install and compute pressure drop",
            "## Function index",
            "## Errors and input rules",
            "## Accuracy and validation",
            "## C library",
            "## JavaScript and WebAssembly",
            "## Python",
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

// Given the guide inputs, when computed, then the example and edge checks succeed.
#[test]
fn convert_valve_flow_coefficients_block_1() -> Result<(), ricemath_fluid_fittings::Error> {
    use ricemath_fluid_fittings::{Error, cv_to_kv, k_to_cv, kv_to_k};
    let cv = 10.0_f64; // US gal/min at 1 psi
    let diameter_m = 0.05; // pipe inner diameter, m
    let kv = cv_to_kv(cv)?;
    let k = kv_to_k(kv, diameter_m)?;
    let recovered_cv = k_to_cv(k, diameter_m)?;
    println!("Kv = {kv} m³/h at 1 bar; K = {k}; Cv = {recovered_cv}");
    assert!((recovered_cv - cv).abs() <= 16.0 * f64::EPSILON * cv);
    assert!(matches!(cv_to_kv(0.0_f64), Err(Error::InvalidInput { .. })));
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
    for link in readme.split("](docs/guide/").skip(1) {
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
    for meter in [
        Meter::Orifice(Taps::Corner),
        Meter::Isa1932Nozzle,
        Meter::LongRadiusNozzle,
        Meter::VenturiNozzle,
    ] {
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
