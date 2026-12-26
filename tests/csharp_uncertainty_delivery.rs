//! Structure of csharp/README.md: plain call first, uncertainty later, side by side; test hooks.

const README: &str = include_str!("../csharp/README.md");
const TESTS: &str = include_str!("../csharp/tests/UncertainTests.cs");
const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

#[test]
fn plain_call_comes_before_any_uncertainty_text() {
    let plain = README
        .find("FluidFittings.CvToK(10.0, 0.05)")
        .expect("plain example");
    let section = README
        .find("## Numbers with an uncertainty")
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
    assert!(text.contains("FluidFittings.CvToK(10.0, 0.05)"));
    assert!(text.contains("FluidFittings.CvToK(new Measured(10.0, 0.5), Measured.Exact(0.05))"));
    assert!(text.contains("The plain calls do not change"));
    assert!(text.contains("Measured.Exact"));
    assert!(text.contains("near_limit: angle"));
}

#[test]
fn documented_numbers_are_checked_by_the_executed_example() {
    for number in ["133.562642", "17.104364", "17.10436"] {
        assert!(README.contains(number), "{number}");
    }
    assert!(TESTS.contains("DocExample") && TESTS.contains("BendMiter"));
}

#[test]
fn tests_cover_ambiguity_and_the_reference_table() {
    assert!(TESTS.contains("FluidFittings.CvToK(10.0f, 0.05f)"));
    assert!(TESTS.contains("uncertain_reference.tsv"));
}

#[test]
fn guide_names_csharp() {
    assert!(GUIDE.contains("C# uses `new Measured(10.0, 0.5)`"));
}
