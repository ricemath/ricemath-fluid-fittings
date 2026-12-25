//! The source package and the free-threaded wheels: the workflow jobs, the features and the keep list.

use std::path::PathBuf;
use std::process::Command;

/// The root of the repository.
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

/// Reads a file below the repository root.
fn repo_file(relative: &str) -> Result<String, String> {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The lines of the job `name` of `wheels.yml`.
fn job(text: &str, name: &str) -> Vec<String> {
    let head = format!("  {name}:");
    text.lines()
        .skip_while(|l| *l != head)
        .skip(1)
        .take_while(|l| !l.starts_with("  ") || l.starts_with("   ") || l.is_empty())
        .map(str::to_string)
        .collect()
}

#[test]
fn workflow_has_sdist_and_freethreaded_jobs_with_extra_artifacts() -> Result<(), String> {
    let text = repo_file(".github/workflows/wheels.yml")?;
    let sdist = job(&text, "sdist").join("\n");
    let free = job(&text, "freethreaded").join("\n");
    assert!(sdist.contains("name: extra-sdist"));
    assert!(sdist.contains("sdist_install_check.sh"));
    assert!(
        !sdist.contains("cargo build"),
        "the sdist job builds no C library"
    );
    assert!(free.contains("name: extra-freethreaded-"));
    assert!(free.contains("--no-default-features --features free-threaded"));
    assert!(free.contains("\"3.14t\""));
    let publish = job(&text, "publish").join("\n");
    assert!(publish.contains("pattern: wheels-*"));
    assert!(!publish.contains("extra-"));
    Ok(())
}

#[test]
fn manifest_has_abi3_default_and_free_threaded_feature() -> Result<(), String> {
    let manifest = repo_file("python/pyo3/Cargo.toml")?;
    assert!(manifest.contains("default = [\"abi3\"]"));
    assert!(manifest.contains("abi3 = [\"pyo3/abi3-py311\"]"));
    assert!(manifest.contains("free-threaded = []"));
    let lib = repo_file("python/pyo3/src/lib.rs")?;
    assert!(lib.contains("pymodule(name = \"_native_pyo3\", gil_used = false)"));
    Ok(())
}

#[test]
fn keep_list_check_fails_when_a_c_function_is_missing() -> Result<(), String> {
    let script = repo_root().join("tools/gen_keep.py");
    let ok = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--check")
        .status()
        .map_err(|e| e.to_string())?;
    assert!(ok.success(), "keep.rs is stale");
    let keep = repo_file("python/pyo3/src/keep.rs")?;
    let line = keep
        .lines()
        .find(|l| l.contains("rm_fluidfittings_version"))
        .ok_or("no version entry")?;
    let cut = keep.replace(&format!("{line}\n"), "");
    assert_ne!(cut, keep);
    let path = std::env::temp_dir().join("keep_cut.rs");
    std::fs::write(&path, cut).map_err(|e| e.to_string())?;
    let stale = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--check")
        .arg("--file")
        .arg(&path)
        .status()
        .map_err(|e| e.to_string())?;
    assert!(!stale.success(), "a missing C function must fail the check");
    Ok(())
}
