//! Structure of docs/go.md: plain call first, uncertainty later, side by side.

const GO_DOC: &str = include_str!("../docs/go.md");

#[test]
fn plain_call_comes_before_any_uncertainty_text() {
    let plain = GO_DOC
        .find("fluidfittings.ChangeKBasis(0.0")
        .expect("plain example");
    let section = GO_DOC
        .find("## Uncertain inputs")
        .expect("uncertainty section");
    assert!(plain < section);
    let intro = &GO_DOC[..plain].to_lowercase();
    assert!(!intro.contains("uncertain") && !intro.contains("standard deviation"));
}

#[test]
fn side_by_side_section_shows_both_calls_and_says_plain_is_unchanged() {
    let section = GO_DOC
        .find("### Plain and U calls side by side")
        .expect("side by side");
    let text = &GO_DOC[section..];
    assert!(text.contains("fluidfittings.ChangeKBasis(0.5, 0.025, 0.05)"));
    assert!(text.contains("fluidfittings.ChangeKBasisU(k1, d1, d2)"));
    assert!(text.contains("The plain call does not change"));
    assert!(text.contains("temperature difference"));
    assert!(text.contains("WarningNearLimit") && text.contains("UnavailableError"));
}
