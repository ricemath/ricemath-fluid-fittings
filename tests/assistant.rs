//! Assistant catalog criteria, exercised through the public Python package.

use std::path::Path;
use std::process::Command;

fn check(mode: Option<&str>) {
    let mut command = Command::new("python3");
    command
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .args(["tools/check_assistant.py", "pyrmathfluidfittings"]);
    if let Some(mode) = mode {
        command.arg(mode);
    }
    let output = command.output().expect("run assistant check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "needs the Python library and installed wheel from the Python gate steps"]
fn missing_entry_wrong_example_and_unmatched_question_are_rejected() {
    check(Some("--self-test"));
}

#[test]
#[ignore = "needs the Python library and installed wheel from the Python gate steps"]
fn all_questions_find_their_function_and_examples_match() {
    check(None);
}

#[test]
#[ignore = "needs the Python library and installed wheel from the Python gate steps"]
fn installed_wheel_contains_equal_assistant_resource() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let python = root.join("target/wheel-venv/bin/python");
    // The gate runs this test after installing the wheel in its fresh virtual environment.
    let output = Command::new(python)
        .current_dir(std::env::temp_dir())
        .env_remove("PYTHONPATH")
        .env_remove("RICEMATH_FLUID_FITTINGS_LIB")
        .args([
            "-I",
            "-c",
            "import importlib.resources, pathlib, sys; p = importlib.resources.files('pyrmathfluidfittings'); assert (p / 'assistant.json').read_bytes() == pathlib.Path(sys.argv[1]).read_bytes(); print('installed assistant resource: equal')",
        ])
        .arg(root.join("docs/assistant/functions.json"))
        .output()
        .expect("run installed wheel Python");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
