//! R uncertain scalar calls, driven offline through `tests/r_uncertain/drive.R`.
//! The driver installs the R package into a temporary library; it needs R and the C library built
//! in target/release (the repository build). Without them the test returns early.

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn run() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let capi = Path::new(root).join("target/release");
    if !capi.join("libricemath_fluid_fittings_capi.so").is_file() {
        return String::from("SKIP library not built");
    }
    let lib = std::env::temp_dir().join(format!("ffit_r_lib_{}", std::process::id()));
    if std::fs::create_dir_all(&lib).is_err() {
        return String::from("SKIP no temporary folder");
    }
    let install = Command::new("R")
        .args(["CMD", "INSTALL", "--no-docs"])
        .arg(format!("--library={}", lib.display()))
        .arg("r")
        .env("RICEMATH_CAPI_DIR", &capi)
        .env(
            "RICEMATH_CAPI_INCLUDE",
            Path::new(root).join("capi/include"),
        )
        .current_dir(root)
        .output();
    match install {
        Ok(o) if o.status.success() => {}
        Ok(o) => return format!("FAIL install: {}", String::from_utf8_lossy(&o.stderr)),
        Err(_) => return String::from("SKIP R is not available"),
    }
    let out = Command::new("Rscript")
        .arg("tests/r_uncertain/drive.R")
        .arg(root)
        .arg(&lib)
        .current_dir(root)
        .output()
        .expect("Rscript runs");
    let _ = std::fs::remove_dir_all(&lib);
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn r_uncertain_behaviours_pass() {
    if !tool_present("R", "--version") || !tool_present("Rscript", "--version") {
        return;
    }
    let text = run();
    if text.starts_with("SKIP") {
        return;
    }
    assert!(text.contains("PASS plain_double"), "{text}");
    assert!(!text.contains("FAIL"), "{text}");
    for name in [
        "uncertain_nominal_bits",
        "independent_variance",
        "same_object_cancels",
        "exact_zero_deviation",
        "reference_table_cv_to_kv",
        "bad_std_dev_nan",
        "bad_nominal",
        "batch_type_error",
        "near_limit_warning",
        "mixed_selector_plain",
    ] {
        assert!(text.contains(&format!("PASS {name}")), "{name}: {text}");
    }
}
