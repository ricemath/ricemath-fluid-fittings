//! Checks of the Fortran measured calls that need no Fortran compiler: the coverage of the
//! generated module and the order and content of the user guidance. The numeric checks run in
//! `fortran/test/check_uncertain.f90` under `fpm test` in `tools/gate.sh`.

const HEADER: &str = include_str!("../capi/include/ricemath_fluid_fittings_uncertain.h");
const MODULE: &str = include_str!("../fortran/src/ricemath_fluidfittings.f90");
const RAW: &str = include_str!("../fortran/src/ricemath_fluidfittings_c.f90");
const README: &str = include_str!("../fortran/README.md");
const QUICKSTART: &str = include_str!("../fortran/examples/quickstart.f90");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

/// Names with a `_propagate` export in the uncertainty header.
fn propagated() -> Vec<String> {
    let mut names = Vec::new();
    for line in HEADER.lines() {
        if let Some(rest) = line.strip_prefix("RM_FF_PROPAGATE(") {
            names.extend(rest.split(')').next().map(str::to_owned));
        } else if let Some(rest) = line.strip_prefix("int32_t rm_fluidfittings_") {
            names.extend(
                rest.split("_propagate(")
                    .next()
                    .filter(|_| rest.contains("_propagate("))
                    .map(str::to_owned),
            );
        }
    }
    names
}

#[test]
fn given_the_c_exports_when_the_module_is_read_then_each_has_a_same_name_measured_specific() {
    let names = propagated();
    assert!(names.len() >= 30, "{names:?}");
    for name in &names {
        let generic = format!(
            "interface {name}\n    module procedure {name}_f64, {name}_f32, {name}_measured"
        );
        assert!(MODULE.contains(&generic), "{name}: generic interface");
        assert!(
            MODULE.contains(&format!("subroutine {name}_measured(")),
            "{name}"
        );
        assert!(
            RAW.contains(&format!("rm_fluidfittings_{name}_propagate")),
            "{name}: raw bind"
        );
    }
}

#[test]
fn given_the_scope_when_compared_then_every_in_scope_function_with_a_real_input_is_covered() {
    let names = propagated();
    for line in SCOPE.lines().filter(|l| l.contains("| in scope |")) {
        let cell = line
            .split('|')
            .nth(1)
            .unwrap_or_default()
            .trim()
            .trim_matches('`');
        if cell.ends_with("_u") || cell.ends_with("_propagate") {
            continue;
        }
        assert!(
            names.iter().any(|n| n == cell),
            "{cell} has no measured call"
        );
    }
}

#[test]
fn given_the_plain_specifics_when_the_module_is_read_then_they_remain() {
    for name in propagated() {
        assert!(
            MODULE.contains(&format!("subroutine {name}_f64(")),
            "{name}"
        );
        assert!(
            MODULE.contains(&format!("subroutine {name}_f32(")),
            "{name}"
        );
    }
}

#[test]
fn given_the_guidance_when_read_then_the_plain_example_comes_first_without_uncertainty_terms() {
    let plain = README.find("## Example").expect("example section");
    let measured = README.find("## Measured inputs").expect("measured section");
    assert!(plain < measured);
    let first = &README[..measured];
    for word in ["uncertain", "std_dev", "measured", "gradient", "near_limit"] {
        assert!(
            !first.to_lowercase().contains(word),
            "{word} before the measured section"
        );
    }
    for word in ["uncertain", "std_dev", "measured"] {
        assert!(
            !QUICKSTART.to_lowercase().contains(word),
            "{word} in the plain example"
        );
    }
}

#[test]
fn given_the_guidance_when_read_then_it_shows_both_calls_and_how_to_read_notes() {
    let section = &README[README.find("## Measured inputs").expect("section")..];
    assert!(section.contains("Side by side"));
    assert!(section.contains("call contraction_sudden(0.1_c_double, 0.05_c_double, k, status)"));
    assert!(section.contains("measured(0.1_c_double, 0.001_c_double)"));
    assert!(section.contains("The plain calls above do not change"));
    assert!(section.contains("note_text(r)"));
    assert!(section.contains("RM_NOTE_NEAR_LIMIT"));
    assert!(section.contains("RM_NOTE_UNAVAILABLE"));
}
