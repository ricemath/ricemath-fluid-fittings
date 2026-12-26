//! Every function with a section in `docs/pages/functions.md` is in the validation report
//! or in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

const PAGE: &str = include_str!("../docs/pages/functions.md");
const REPORT: &str = include_str!("../docs/validation-report.json");

/// Documented functions that have no reference rows, each with the reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "expansion_sudden_batch",
        "slice wrapper of expansion_sudden; checked against the scalar function, no reference rows",
    ),
    (
        "change_k_basis_batch",
        "slice wrapper of change_k_basis; checked against the scalar function, no reference rows",
    ),
    (
        "pressure_drop_batch",
        "slice wrapper of pressure_drop; checked against the scalar function, no reference rows",
    ),
    (
        "k_from_pressure_drop_batch",
        "slice wrapper of k_from_pressure_drop; checked against the scalar function, no reference rows",
    ),
    (
        "isa_1932_nozzle_coefficient",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "long_radius_nozzle_coefficient",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "venturi_nozzle_coefficient",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "orifice_quarter_circle_coefficient",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "cv_to_kv",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "kv_to_cv",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "k_to_kv",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "kv_to_k",
        "withdrawn (docs/withdrawn.txt); the report no longer replays it",
    ),
    (
        "batch_kernel",
        "helper that applies a scalar function to slices; no reference rows",
    ),
];

fn documented(page: &str) -> BTreeSet<String> {
    page.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|name| name.trim().to_string())
        .collect()
}

fn reported(report: &str) -> BTreeSet<String> {
    report
        .lines()
        .filter_map(|l| l.split("\"name\": \"").nth(1))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_string)
        .collect()
}

/// The problems of a page, a report and a list: an empty vector means the three agree.
fn problems(page: &str, report: &str, list: &[(&str, &str)]) -> Vec<String> {
    let (docs, rep) = (documented(page), reported(report));
    let mut out = Vec::new();
    for name in &docs {
        let listed = list.iter().any(|(n, _)| n == name);
        if !rep.contains(name) && !listed {
            out.push(format!(
                "{name}: not in the report and not in NOT_IN_REPORT"
            ));
        }
    }
    for (name, reason) in list {
        if rep.contains(*name) {
            out.push(format!("{name}: in the report and in NOT_IN_REPORT"));
        }
        if reason.trim().is_empty() {
            out.push(format!("{name}: no reason"));
        }
        if !docs.contains(*name) {
            out.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
    }
    out
}

// Given the page, the report and the list, when compared, then they agree.
#[test]
fn every_documented_function_is_reported_or_listed() {
    assert_eq!(problems(PAGE, REPORT, NOT_IN_REPORT), Vec::<String>::new());
}

// Given the five functions of this row, when the report is read, then each has f64 and f32 lines.
#[test]
fn new_functions_have_both_types() {
    for name in [
        "contraction_beveled",
        "diffuser_curved",
        "diffuser_pipe_reducer",
        "entrance_beveled_orifice",
        "orifice_coefficient_from_loss",
    ] {
        for kind in ["f64", "f32"] {
            let want = format!("{{\"name\": \"{name}\", \"type\": \"{kind}\"");
            assert!(REPORT.contains(&want), "{name} {kind}");
        }
    }
}

// Given a documented function that is nowhere, when checked, then the check fails.
#[test]
fn missing_function_is_found() {
    let page = format!("{PAGE}\n### invented_function\n");
    let found = problems(&page, REPORT, NOT_IN_REPORT);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("invented_function"));
}

// Given a name in the list that is in the report too, when checked, then the check fails.
#[test]
fn listed_and_reported_is_found() {
    let mut list = NOT_IN_REPORT.to_vec();
    list.push(("bend_miter", "wrong"));
    let found = problems(PAGE, REPORT, &list);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("in the report and in NOT_IN_REPORT"));
}

// Given a listed name without a reason, when checked, then the check fails.
#[test]
fn listed_without_reason_is_found() {
    let found = problems(PAGE, REPORT, &[("batch_kernel", " ")]);
    assert!(found.iter().any(|f| f.contains("no reason")), "{found:?}");
}
