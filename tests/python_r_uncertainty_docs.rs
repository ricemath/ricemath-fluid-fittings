//! Structure of the Python and R user pages: plain call first, uncertainty later, side by side.
//! Coverage of every scoped function is checked against the function lists of both bindings.

const PYTHON_README: &str = include_str!("../python/README.md");
const PYTHON_GUIDE: &str = include_str!("../docs/python.md");
const R_README: &str = include_str!("../r/README.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

fn pages() -> [(&'static str, &'static str, &'static str); 3] {
    [
        (
            "python/README.md",
            PYTHON_README,
            "ff.pressure_drop(0.5, 1000.0, 2.0)",
        ),
        (
            "docs/python.md",
            PYTHON_GUIDE,
            "ff.pressure_drop(0.5, 1000.0, 2.0)",
        ),
        ("r/README.md", R_README, "pressure_drop(0.5, 1000, 2)"),
    ]
}

#[test]
fn text_before_the_uncertainty_section_never_mentions_uncertainty() {
    for (name, text, _) in pages() {
        let section = text.find("\n## Uncertain inputs").expect(name);
        let before = text[..section].to_lowercase();
        assert!(!before.contains("uncertain"), "{name}: early mention");
        assert!(!before.contains("std_dev"), "{name}: early mention");
    }
}

#[test]
fn side_by_side_section_shows_both_calls_and_says_plain_is_unchanged() {
    for (name, text, call) in pages() {
        let start = text
            .find("### Plain and uncertain calls side by side")
            .expect(name);
        let section = &text[start..];
        assert!(section.contains(call), "{name}");
        assert!(section.contains("pressure_drop(k, 1000"), "{name}");
        assert!(section.contains("The plain call does not change"), "{name}");
        assert!(section.contains("same function name"), "{name}");
        assert!(section.contains("argument order"), "{name}");
        assert!(
            section.contains("NearLimitWarning") || section.contains("near_limit"),
            "{name}"
        );
    }
}

#[test]
fn every_scoped_function_is_in_both_bindings() {
    let names: Vec<&str> = SCOPE
        .lines()
        .filter(|l| l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1))
        .filter(|n| !n.ends_with("_u") && !n.ends_with("_propagate"))
        .filter(|n| !n.ends_with("_batch") && *n != "batch_kernel")
        .collect();
    assert!(names.len() > 30, "{}", names.len());
    for n in names {
        assert!(PYTHON_README.contains(&format!("### `{n}`")), "python {n}");
        assert!(R_README.contains(&format!("### {n}\n")), "r {n}");
    }
}
