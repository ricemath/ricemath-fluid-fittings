//! The Python package has each number form of docs/number-forms.tsv, or its page says why not.

use std::process::Command;

fn run(mode: &str) {
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .args(["-I", "tests/python_forms/check_forms.py", mode])
        .output()
        .expect("run the Python form check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "needs the C library from the Python gate steps"]
fn each_form_of_the_list_is_there_or_the_page_says_why_not() {
    run("coverage");
}

#[test]
#[ignore = "needs the C library from the Python gate steps"]
fn each_form_of_each_function_matches_the_plain_function() {
    run("forms");
}

#[test]
#[ignore = "needs the C library from the Python gate steps"]
fn two_to_the_53_plus_1_a_zero_denominator_and_f32_range_are_errors() {
    run("edges");
}
