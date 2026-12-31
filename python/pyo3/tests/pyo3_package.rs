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
        &[
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ],
    )?;
    assert!(ok, "cargo metadata failed");
    assert!(meta.contains("ricemath-fluid-fittings-capi"));
    assert!(
        !meta.contains("pyrmathfluidfittings-pyo3"),
        "python/pyo3 is a member"
    );
    let manifest = common::read(&root.join("Cargo.toml"))?;
    assert_eq!(
        table(&manifest, "[workspace]"),
        [
            "members = [\"capi\", \"wasm\"]",
            "exclude = [\"python/pyo3\"]"
        ]
    );
    // Compare with the historical manifest, except for the workspace entry, the SIMD
    // feature, the repository URL, the version and the removed root publish guard.
    let blank_version = |text: &str| -> String {
        let mut in_include = false;
        text.lines()
            // The `include` list changes with the package tests (task FFIT-PACKAGE-IS-TESTED).
            .filter(|l| {
                if l.starts_with("include = [") {
                    in_include = true;
                }
                let keep = !in_include;
                if in_include && *l == "]" {
                    in_include = false;
                }
                keep
            })
            .filter(|l| !l.starts_with("repository = "))
            .filter(|l| *l != "simd = []")
            .map(|l| {
                if l.starts_with("version = ") {
                    "version = _"
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let entry = "exclude = [\"python/pyo3\"]\n";
    // Baseline: the root manifest of commit 0bec21dc (owner decision 2026-12-09).
    let (ok, before) = run(&root, "git", &["show", "0bec21dc:Cargo.toml"])?;
    assert!(ok, "git show 0bec21dc failed");
    let before = before.replacen(
        "# Guard: refuses `cargo publish`. The owner removes it for the first publish of the name.\npublish = false\n",
        "",
        1,
    );
    assert_eq!(
        blank_version(
            &manifest
                .replacen(entry, "", 1)
                // Owner exception 2026-12-25: the shared number crate and its patch.
                // Owner decision (exact libm): the pin `=0.2.16` replaces the baseline `0.2`.
                .replacen("libm = \"=0.2.16\"", "libm = \"0.2\"", 1)
                .replacen("num_core = { package = \"ricemath-core\", version = \"0.1.3\" }\n", "", 1)
                .replacen(
                    "[patch.crates-io]\nricemath-core = { path = \"vendor/generated/num-core\" }\n\n",
                    "",
                    1
                )
        ),
        blank_version(&before.replacen(entry, "", 1))
    );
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
    assert!(deps.contains(&"pyo3 = { version = \"=0.30.1\", features = [\"extension-module\"] }"));
    assert_eq!(
        table(&manifest, "[workspace.lints.rust]"),
        table(&root, "[workspace.lints.rust]")
    );
    assert_eq!(
        table(&manifest, "[workspace.lints.clippy]"),
        table(&root, "[workspace.lints.clippy]")
    );
    assert_ne!(table(&manifest, "[workspace.lints.clippy]").len(), 0);
    assert_eq!(table(&manifest, "[lints]"), vec!["workspace = true"]);
    assert!(dir.join("Cargo.lock").is_file());
    let lock = common::read(&dir.join("Cargo.lock"))?;
    assert!(lock.contains("name = \"pyo3\"\nversion = \"0.30.1\""));
    Ok(())
}

#[test]
fn compiled_module_imports_by_its_full_name() -> Result<(), String> {
    let script = "import sys\nsys.path.insert(0, sys.argv[1])\n\
                  import pyrmathfluidfittings._native_pyo3 as m\nprint(m.__name__)\n";
    let out = common::run_python("import", script)?;
    assert_eq!(out.trim(), "pyrmathfluidfittings._native_pyo3");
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
        for tail in [" {", " fn", " impl", " extern", "("] {
            let pattern = format!("{unsafe_word}{tail}");
            assert!(!is_rust || !text.contains(&pattern), "{}", file.display());
        }
        let banned = ["num", "py"].concat();
        assert!(
            !text.contains(&format!("name = \"{banned}\"")),
            "{}",
            file.display()
        );
        assert!(!text.contains(&format!("{banned} =")), "{}", file.display());
    }
    Ok(())
}
