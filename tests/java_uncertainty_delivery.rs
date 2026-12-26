//! Structure of java/README.md: plain call first, uncertainty later, side by side; gate hooks.

const README: &str = include_str!("../java/README.md");
const GATE: &str = include_str!("../tools/gate.sh");
const EXAMPLE: &str = include_str!("../java/src/test/java/DocExampleTest.java");

#[test]
fn plain_call_comes_before_any_uncertainty_text() {
    let plain = README
        .find("FluidFittings.cvToK(10.0, 0.05)")
        .expect("plain example");
    let section = README
        .find("## Uncertain inputs")
        .expect("uncertainty section");
    assert!(plain < section);
    let intro = README[..plain].to_lowercase();
    assert!(!intro.contains("uncertain") && !intro.contains("standard deviation"));
}

#[test]
fn side_by_side_section_shows_both_calls_and_says_plain_is_unchanged() {
    let start = README
        .find("### Plain and measured calls side by side")
        .expect("side by side");
    let text = &README[start..];
    assert!(text.contains("FluidFittings.cvToK(10.0, 0.05)"));
    assert!(text.contains("FluidFittings.cvToK(new Measured(10.0, 0.5), Measured.exact(0.05))"));
    assert!(text.contains("The plain calls do not change"));
    assert!(text.contains("Measured.exact(10.0)"));
    assert!(text.contains("near_limit") && text.contains("UNAVAILABLE"));
}

#[test]
fn documented_numbers_are_checked_by_the_executed_example() {
    for number in ["133.562642", "13.356264", "-26.712528"] {
        assert!(README.contains(number) && EXAMPLE.contains(number));
    }
    assert!(EXAMPLE.contains("near_limit: angle"));
}

#[test]
fn gate_runs_the_java_uncertainty_tests() {
    for test in [
        "DocExampleTest",
        "UncertainTest",
        "OverloadTest",
        "ReplayTest",
    ] {
        assert!(GATE.contains(test), "{test}");
    }
}
