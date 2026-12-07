//! Scenarios of `python/tests/features/pyo3_package.feature`.

mod common;

use std::path::Path;
use std::process::Command;

/// The lines of the TOML table `header` up to the next table, without blank lines.
fn table<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    text.lines()
        .skip_while(|l| l.trim() != header)
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect()
}

fn run(dir: &Path, program: &str, args: &[&str]) -> Result<(bool, String), String> {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

#[test]
fn pyo3_package_is_outside_the_root_workspace() -> Result<(), String> {
    let root = common::repo_root();
    let (ok, meta) = run(
        &root,
        "cargo",
        &["metadata", "--offline", "--no-deps", "--format-version", "1"],
    )?;
    assert!(ok, "cargo metadata failed");
    assert!(meta.contains("ricemath-fluid-fittings-capi"));
    assert!(!meta.contains("pyrmfluidfittings-pyo3"), "python/pyo3 is a member");
    let manifest = common::read(&root.join("Cargo.toml"))?;
    assert_eq!(
        table(&manifest, "[workspace]"),
        ["members = [\"capi\", \"wasm\"]", "exclude = [\"python/pyo3\"]"]
    );
    // The only change of the root manifest against the base branch, when git has it.
    let (has_base, base) = run(&root, "git", &["merge-base", "HEAD", "dev-001"])?;
    if has_base {
        let (ok, diff) = run(
            &root,
            "git",
            &["diff", "--unified=0", base.trim(), "--", "Cargo.toml"],
        )?;
        assert!(ok, "git diff failed");
        let changed: Vec<&str> = diff
            .lines()
            .filter(|l| l.starts_with(['+', '-']) && !l.starts_with("+++") && !l.starts_with("---"))
            .collect();
        assert!(
            changed.is_empty() || changed == ["+exclude = [\"python/pyo3\"]"],
            "{changed:?}"
        );
    }
    Ok(())
}

#[test]
fn pyo3_package_manifest_is_pinned_and_linted() -> Result<(), String> {
    let dir = common::package_dir();
    let manifest = common::read(&dir.join("Cargo.toml"))?;
    let root = common::read(&common::repo_root().join("Cargo.toml"))?;
    assert!(table(&manifest, "[lib]").contains(&"crate-type = [\"cdylib\"]"));
    assert!(table(&manifest, "[lib]").contains(&"name = \"_native_pyo3\""));
    let deps = table(&manifest, "[dependencies]");
    assert!(deps.contains(
        &"pyo3 = { version = \"=0.30.1\", features = [\"abi3-py311\", \"extension-module\"] }"
    ));
    assert_eq!(
        table(&manifest, "[lints.rust]"),
        table(&root, "[workspace.lints.rust]")
    );
    assert_eq!(
        table(&manifest, "[lints.clippy]"),
        table(&root, "[workspace.lints.clippy]")
    );
    assert!(!table(&manifest, "[lints.clippy]").is_empty());
    assert!(dir.join("Cargo.lock").is_file());
    let lock = common::read(&dir.join("Cargo.lock"))?;
    assert!(lock.contains("name = \"pyo3\"\nversion = \"0.30.1\""));
    Ok(())
}

#[test]
fn compiled_module_imports_by_its_full_name() -> Result<(), String> {
    let script = "import sys\nsys.path.insert(0, sys.argv[1])\n\
                  import pyrmfluidfittings._native_pyo3 as m\nprint(m.__name__)\n";
    let out = common::run_python("import", script)?;
    assert_eq!(out.trim(), "pyrmfluidfittings._native_pyo3");
    Ok(())
}

#[test]
fn no_unsafe_and_no_numpy_crate() -> Result<(), String> {
    let dir = common::package_dir();
    let mut files = vec![dir.join("Cargo.toml"), dir.join("Cargo.lock")];
    for sub in ["src", "tests", "tests/common"] {
        let entries = std::fs::read_dir(dir.join(sub)).map_err(|e| e.to_string())?;
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_some_and(|x| x == "rs") {
                files.push(path);
            }
        }
    }
    let unsafe_word = ["un", "safe"].concat();
    for file in files {
        let text = common::read(&file)?;
        let is_rust = file.extension().is_some_and(|x| x == "rs");
        assert!(
            !is_rust || !text.contains(&unsafe_word),
            "{}",
            file.display()
        );
        assert!(!text.contains("name = \"numpy\""), "{}", file.display());
        assert!(!text.contains("numpy ="), "{}", file.display());
    }
    Ok(())
}
