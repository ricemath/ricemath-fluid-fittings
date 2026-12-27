//! Structure of docs/perl.md and of the Perl measured path (the Perl tests need `FFI::Platypus`).

const PERL_DOC: &str = include_str!("../docs/perl.md");
const PERL_SRC: &str = include_str!("../perl/lib/Math/RiceMath/FluidFittings.pm");
const PERL_FFI: &str = include_str!("../perl/lib/Math/RiceMath/FluidFittings/FFI.pm");

#[test]
fn plain_call_comes_before_any_uncertainty_text() {
    let plain = PERL_DOC
        .find("pressure_drop(2, 1000, 3)")
        .expect("plain example");
    let section = PERL_DOC.find("## Uncertain inputs").expect("section");
    assert!(plain < section);
    let intro = PERL_DOC[..plain].to_lowercase();
    assert!(!intro.contains("uncertain") && !intro.contains("standard deviation"));
}

#[test]
fn side_by_side_section_pairs_calls_and_states_the_rules() {
    let at = PERL_DOC
        .find("### Plain and measured calls side by side")
        .expect("side by side");
    let text = &PERL_DOC[at..];
    assert!(text.contains("change_k_basis( 0.5, 0.025, 0.05 )"));
    assert!(text.contains("{ value => 0.5, std_dev => 0.05 }"));
    assert!(text.contains("The plain call does not change"));
    assert!(text.contains("treats the inputs as independent"));
    assert!(text.contains("temperature difference"));
    assert!(text.contains("### Correlated inputs") && text.contains("gradient"));
    assert!(text.contains("near_limit") && text.contains("NoValue"));
}

#[test]
fn numeric_path_checks_for_a_reference_before_the_plain_call() {
    let check = PERL_SRC.find("grep {ref} @_").expect("ref test");
    let plain = PERL_SRC.find("->function(").expect("plain call");
    assert!(check < plain);
    assert!(PERL_SRC.contains("would lose the correlation"));
    assert!(PERL_SRC.contains("near_limit"));
    assert!(PERL_FFI.contains("_propagate"));
}
