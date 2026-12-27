//! Structure of docs/matlab.md and of the MATLAB measured path (the Octave tests run in the gate).

const MATLAB_DOC: &str = include_str!("../docs/matlab.md");
const MEX_SRC: &str = include_str!("../matlab/src/mex_core.c");
const CALL_SRC: &str = include_str!("../matlab/src/ricemath_fluidfittings_call.m");
const MEX_TABLE: &str = include_str!("../matlab/generated/ricemath_fluidfittings_mex_table.h");
const OCTAVE_TEST: &str = include_str!("../matlab/tests/test_measured.m");

#[test]
fn plain_call_comes_before_any_uncertainty_text() {
    let plain = MATLAB_DOC
        .find("entrance_beveled_orifice(0.1, 0.05, 0.01, 45)")
        .expect("plain example");
    let section = MATLAB_DOC.find("## Measured inputs").expect("section");
    assert!(plain < section);
    let intro = MATLAB_DOC[..section].to_lowercase();
    assert!(!intro.contains("uncertain") && !intro.contains("standard deviation"));
}

#[test]
fn side_by_side_section_pairs_calls_and_states_the_rules() {
    let at = MATLAB_DOC
        .find("### Plain and measured calls side by side")
        .expect("side by side");
    let text = &MATLAB_DOC[at..];
    assert!(text.contains("f(0.5, 0.025, 0.05)"));
    assert!(text.contains("struct('value', 0.5, 'std_dev', 0.05)"));
    assert!(text.contains("The plain call does not change"));
    assert!(text.contains("treats the inputs as independent"));
    assert!(text.contains("### Correlated inputs") && text.contains("gradient"));
    assert!(text.contains("ricemath:fluidfittings:near_limit"));
    assert!(text.contains("stored in a plain `double` variable cannot be recognized"));
}

#[test]
fn numeric_path_checks_the_class_before_it_looks_at_a_struct() {
    let check = CALL_SRC.find("isa(value, 'double')").expect("class test");
    let measured = CALL_SRC.find("isstruct").expect("struct test");
    assert!(check < measured);
    let numeric = MEX_SRC.find("memcmp(shape").expect("numeric check");
    let inspect = MEX_SRC.find("has_struct(nrhs, prhs)").expect("struct scan");
    assert!(numeric < inspect);
    assert!(MEX_SRC.contains("Struct arrays are not accepted"));
    assert!(MEX_SRC.contains("ricemath:fluidfittings:unavailable"));
}

#[test]
fn every_propagating_function_has_a_measured_adapter() {
    let adapters = MEX_TABLE.matches("static int32_t measured_").count();
    assert!(adapters >= 35, "{adapters} adapters");
    assert!(MEX_TABLE.contains("_propagate(code, value, std_dev, NULL"));
    assert!(MEX_TABLE.contains("_propagate(value, std_dev, code, NULL"));
}

#[test]
fn octave_tests_cover_reference_errors_limits_and_plain_calls() {
    assert!(OCTAVE_TEST.contains("uncertain_reference.tsv"));
    assert!(OCTAVE_TEST.contains("Struct") || OCTAVE_TEST.contains("struct array"));
    assert!(OCTAVE_TEST.contains("ricemath:fluidfittings:near_limit"));
    assert!(OCTAVE_TEST.contains("class(value), 'double'"));
}
