//! Scenarios of `python/tests/features/pyo3_wheel.feature` and `pyo3_replay.feature`.
//!
//! The ignored tests need the wheel that the gate wheel step builds: `PYRMATH_WHEEL` names the
//! wheel file and `PYRMATH_WHEEL_PYTHON` the python of the fresh virtual environment that has it.

use std::path::PathBuf;
use std::process::Command;

/// The root of the repository. This file does not use `mod common`: it needs no develop-mode
/// install, and the unused helpers of that module would fail the dead-code lint.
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

/// The path in the environment variable `name`.
fn env_path(name: &str) -> Result<PathBuf, String> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| format!("{name} is not set (the gate wheel step sets it)"))
}

/// Runs `python` in isolated mode with `args`, outside the repository, and returns stdout.
fn run(python: &PathBuf, args: &[&str]) -> Result<String, String> {
    let output = Command::new(python)
        .arg("-I")
        .args(args)
        .current_dir(std::env::temp_dir())
        .env_remove("PYTHONPATH")
        .env_remove("RICEMATH_FLUID_FITTINGS_LIB")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .map_err(|e| format!("{}: {e}", python.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        Ok(stdout)
    } else {
        Err(format!(
            "{} failed: {stdout}{}",
            python.display(),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

#[test]
fn pyproject_builds_with_maturin_pyo3_abi3() -> Result<(), String> {
    let text = repo_file("python/pyproject.toml")?;
    for line in [
        "build-backend = \"maturin\"",
        "bindings = \"pyo3\"",
        "module-name = \"pyrmathfluidfittings._native_pyo3\"",
        "manifest-path = \"pyo3/Cargo.toml\"",
    ] {
        assert!(text.lines().any(|l| l.trim() == line), "missing: {line}");
    }
    assert!(!text.contains("setuptools"));
    let manifest = repo_file("python/pyo3/Cargo.toml")?;
    assert!(manifest.contains("abi3 = [\"pyo3/abi3-py311\"]"));
    assert!(manifest.contains("default = [\"abi3\"]"));
    assert!(manifest.contains("free-threaded = []"));
    Ok(())
}

#[test]
fn wheels_workflow_builds_with_maturin_without_secrets() -> Result<(), String> {
    let text = repo_file(".github/workflows/wheels.yml")?;
    // The template builds with the maturin module inside the manylinux image or on the runner.
    assert!(text.contains("-m maturin build --release --locked"));
    assert!(text.contains("LIB_PYTHON_PACKAGE: pyrmathfluidfittings"));
    for runner in [
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    ] {
        assert!(text.contains(runner), "missing runner {runner}");
    }
    // `--release` is the optimised-build flag of maturin, not a GitHub release.
    let lower = text.to_lowercase().replace("--release", "");
    // The publish job uses PyPI trusted publishing: no secret, no twine, no password.
    for word in ["secrets", "twine", "password"] {
        assert!(!lower.contains(word), "wheels.yml names {word}");
    }
    assert!(text.contains("pypa/gh-action-pypi-publish@"));
    assert!(!lower.contains("release\n") && !lower.contains("release:"));
    for line in text.lines().filter(|l| l.contains("uses: ")) {
        let pin = line
            .split('@')
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .ok_or_else(|| format!("unpinned action: {line}"))?;
        assert!(
            pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit()),
            "action is not pinned to a commit: {line}"
        );
    }
    Ok(())
}

#[test]
fn docs_describe_the_compiled_module() -> Result<(), String> {
    let text = repo_file("docs/python.md")?;
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("the wheel uses the compiled module `pyrmathfluidfittings._native_pyo3`")
    );
    assert!(
        !flat.contains("OVERHEAD_"),
        "the overhead numbers are not filled in"
    );
    assert!(text.contains("## Call overhead: ctypes vs pyo3"));
    assert!(!text.contains("setup.py"));
    Ok(())
}

#[test]
#[ignore = "needs the wheel of the gate wheel step (PYRMATH_WHEEL)"]
fn wheel_holds_pyo3_module_and_ctypes_layer() -> Result<(), String> {
    let wheel = env_path("PYRMATH_WHEEL")?;
    let name = wheel
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    assert!(name.contains("-cp311-abi3-"), "not an abi3 wheel: {name}");
    let wheel_text = wheel.to_string_lossy().into_owned();
    let listing = run(
        &PathBuf::from("python3"),
        &["-m", "zipfile", "-l", &wheel_text],
    )?;
    let files: Vec<&str> = listing
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    for file in [
        "pyrmathfluidfittings/_native_pyo3.abi3.so",
        "pyrmathfluidfittings/__init__.py",
        "pyrmathfluidfittings/_native.py",
        "pyrmathfluidfittings/_functions.py",
        "pyrmathfluidfittings/_errors.py",
        "pyrmathfluidfittings/py.typed",
        "pyrmathfluidfittings/__init__.pyi",
    ] {
        assert!(files.contains(&file), "wheel has no {file}: {listing}");
    }
    Ok(())
}

#[test]
#[ignore = "needs the fresh virtual environment of the gate wheel step (PYRMATH_WHEEL_PYTHON)"]
fn installed_wheel_uses_the_compiled_module() -> Result<(), String> {
    let python = env_path("PYRMATH_WHEEL_PYTHON")?;
    let out = run(
        &python,
        &[
            "-c",
            r#"
import sys
import pyrmathfluidfittings as p
m = sys.modules["pyrmathfluidfittings._native_pyo3"]
assert m.__file__.endswith(".abi3.so"), m.__file__
assert "wheel-venv" in m.__file__, m.__file__
assert p.expansion_sudden.__module__ == "pyrmathfluidfittings._native_pyo3"
assert p.mass_flow_f32.__module__ == "pyrmathfluidfittings._native_pyo3"
assert "pyrmathfluidfittings._native" not in sys.modules
print(m.__name__)
"#,
        ],
    )?;
    assert_eq!(out.trim(), "pyrmathfluidfittings._native_pyo3");
    Ok(())
}

#[test]
#[ignore = "needs the fresh virtual environment of the gate wheel step (PYRMATH_WHEEL_PYTHON)"]
fn fixture_replay_through_pyo3_has_equal_bits() -> Result<(), String> {
    let python = env_path("PYRMATH_WHEEL_PYTHON")?;
    let replay = repo_root().join("python/tests/test_replay.py");
    let results = repo_root().join("target/python/fixture_results.tsv");
    let output = Command::new(&python)
        .args(["-m", "pytest", "-q", "-p", "no:cacheprovider"])
        .arg(&replay)
        .current_dir(std::env::temp_dir())
        .env_remove("PYTHONPATH")
        .env_remove("RICEMATH_FLUID_FITTINGS_LIB")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("PYRMATHFLUIDFITTINGS_LAYER", "pyo3")
        .env("RICEMATH_FLUID_FITTINGS_RESULTS", &results)
        .output()
        .map_err(|e| format!("{}: {e}", python.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "replay failed: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("passed") && !stdout.contains("skipped"));
    Ok(())
}
