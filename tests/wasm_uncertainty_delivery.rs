//! Structure of the JavaScript pages and declarations for measured inputs (wasm/js/README.md,
//! docs/wasm.md, wasm/js/fluid-fittings.d.ts, wasm/js/fluid-fittings.js).

const README: &str = include_str!("../wasm/js/README.md");
const PAGE: &str = include_str!("../docs/wasm.md");
const DTS: &str = include_str!("../wasm/js/fluid-fittings.d.ts");
const JS: &str = include_str!("../wasm/js/fluid-fittings.js");

#[test]
fn readme_plain_calls_come_first_without_uncertainty_words() {
    let section = README.find("## Measured inputs").expect("measured section");
    let plain = README.find("m.f64.cvToK(10, 0.1)").expect("plain example");
    assert!(plain < section);
    let intro = README[..section].to_lowercase();
    assert!(!intro.contains("uncertain") && !intro.contains("standard deviation"));
}

#[test]
fn readme_pairs_plain_and_measured_calls_and_explains_correlation() {
    let text = &README[README.find("## Measured inputs").unwrap()..];
    assert!(text.contains("m.f64.changeKBasis(0.5, 0.1, 0.05)"));
    assert!(text.contains("{ value: 0.1, stdDev: 0.001 }"));
    assert!(text.contains("The plain call does not change"));
    assert!(text.contains("independent"));
    assert!(text.contains("gradient"));
    assert!(text.contains("temperature difference"));
    assert!(text.contains("near_limit") && text.contains("console.warn"));
}

#[test]
fn user_page_has_the_same_statements() {
    let text = &PAGE[PAGE.find("## Measured inputs").expect("section")..];
    assert!(text.contains("### Plain and measured calls side by side"));
    assert!(text.contains("The plain call does not change"));
    assert!(text.contains("The inputs are independent"));
    assert!(text.contains("temperature difference"));
    assert!(text.contains("rm_fluidfittings_wasm_propagate"));
}

#[test]
fn declarations_put_the_plain_overload_first() {
    let plain = DTS
        .find("changeKBasis(k1: number, d1: number, d2: number): number;")
        .expect("plain overload");
    let measured = DTS
        .find("changeKBasis(k1: Input, d1: Input, d2: Input): MeasuredResult;")
        .expect("measured overload");
    assert!(plain < measured);
    assert!(DTS.contains(
        "orificeCoefficient(d: Input, d_o: Input, re_d: Input, taps: number): MeasuredResult;"
    ));
}

#[test]
fn numeric_path_checks_for_records_only_after_a_nonnumber() {
    let at = JS
        .find("if (typeof args[i] !== 'number') return measured(name, args);")
        .expect("guard");
    let plain = JS[at..]
        .find("return call(name, args);")
        .expect("plain call");
    assert!(plain > 0);
    // The record test is a function used only by `measured`, never by `call`.
    let call = JS
        .find("const call = (name, args, target = callExport) => {")
        .expect("call");
    let call_end = JS[call..]
        .find("The call with measured inputs")
        .expect("measured");
    assert!(!JS[call..call + call_end].contains("stdDev"));
}
