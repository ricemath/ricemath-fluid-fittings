//! Python uncertain scalar calls, driven offline through `tests/python_uncertain/drive.py`.
//! The driver needs the C library built in target/release (the repository build).

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn run() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let lib = Path::new(root).join("target/release/libricemath_fluid_fittings_capi.so");
    if !lib.is_file() {
        return String::from("SKIP library not built");
    }
    let out = Command::new("python3")
        .args(["-I", "tests/python_uncertain/drive.py", root])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn python_uncertain_behaviours_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    let text = run();
    if text.starts_with("SKIP") {
        return;
    }
    assert!(text.contains("PASS plain_float"), "{text}");
    assert!(!text.contains("FAIL"), "{text}");
    for name in [
        "uncertain_nominal_bits",
        "independent_variance",
        "same_object_cancels",
        "exact_zero_deviation",
        "bad_std_dev_nan",
        "near_limit_warning",
    ] {
        assert!(text.contains(&format!("PASS {name}")), "{name}: {text}");
    }
}
