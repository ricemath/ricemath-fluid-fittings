//! Offline check: release-ci.yml tests the unpacked crate package in the jobs native, Alpine and emulated.
#![cfg(test)]

use std::{fs, path::PathBuf};

fn read(relative: &str) -> std::io::Result<String> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
}

/// The text of one job: from its header to the next job header.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let Some((_, rest)) = text.split_once(head.as_str()) else {
        return "";
    };
    let mut end = rest.len();
    for (index, _) in rest.match_indices("\n  ") {
        let tail = rest.get(index + 3..).unwrap_or_default();
        if !tail.starts_with(' ') && !tail.starts_with('\n') && tail.contains(":\n") {
            end = index;
            break;
        }
    }
    rest.get(..end).unwrap_or(rest)
}

fn unpacks_package(job: &str) -> bool {
    job.contains("cargo package --no-verify --locked --allow-dirty --config")
        && job.contains("expected exactly one .crate file")
        && job.contains("tar -xzf")
        && job.contains("cp -R vendor/generated/num-core")
        && job.contains("only for this test")
}

fn check(text: &str) -> Result<(), String> {
    let native = job(text, "native");
    let alpine = job(text, "musl");
    let emulated = job(text, "emulated");
    let exclude = "--workspace --exclude \"$LIB_CRATE\"";
    for (name, body) in [("native", native), ("musl", alpine), ("emulated", emulated)] {
        if !unpacks_package(body) {
            return Err(format!("{name}: the unpacked package is not tested"));
        }
        if !body.contains(exclude) {
            return Err(format!(
                "{name}: the workspace test does not exclude the core crate"
            ));
        }
    }
    if !native.contains("cargo test --release --config") || !native.contains("cygpath -u") {
        return Err("native: needs cargo test --release in the folder and cygpath -u".into());
    }
    if !alpine.contains("\"${CARGO_TARGET_DIR:-target}/package/") {
        return Err("musl: the package folder is not CARGO_TARGET_DIR/package".into());
    }
    if !emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml")
        || !emulated.contains("cross test --release --target ${{ matrix.target }} --config")
    {
        return Err(
            "emulated: cross test in the unpacked folder with CROSS_CONFIG is missing".into(),
        );
    }
    Ok(())
}

#[test]
fn given_release_ci_when_read_then_the_package_is_tested_in_three_jobs() -> std::io::Result<()> {
    let text = read(".github/workflows/release-ci.yml")?;
    assert_eq!(check(&text), Ok(()));
    Ok(())
}

#[test]
fn given_the_template_when_read_then_it_has_the_same_package_steps() -> std::io::Result<()> {
    let text = read("docs/sources/ci-template/release-ci.yml")?;
    assert_eq!(check(&text), Ok(()));
    Ok(())
}

#[test]
fn given_a_workflow_without_the_steps_when_checked_then_it_fails() {
    assert!(check("jobs:\n  native:\n    steps: []\n").is_err());
}

#[test]
fn given_cross_toml_when_read_then_each_target_has_a_table_and_two_run_native()
-> std::io::Result<()> {
    let ci = read(".github/workflows/release-ci.yml")?;
    let cross = read(".github/cross.toml")?;
    let targets: Vec<&str> = ci
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .filter(|name| name.ends_with("-linux-gnu") || name.ends_with("-gnueabihf"))
        .collect();
    assert_eq!(targets.len(), 5);
    for target in targets {
        assert!(cross.contains(&format!("[target.{target}]")), "{target}");
    }
    assert_eq!(cross.matches("runner = \"native\"").count(), 2);
    Ok(())
}
