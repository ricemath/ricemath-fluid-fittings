//! Offline contract checks for C release archives and their documentation.

use std::{fs, path::PathBuf};

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> std::io::Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(relative))
}

fn workflow() -> std::io::Result<String> {
    read(".github/workflows/c-release.yml")
}

// This checks the deliberately fixed job layout; unknown guards fail closed.
fn release_is_tag_only(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let job = release.split("    steps:\n").next().unwrap_or_default();
    let guards: Vec<_> = job
        .lines()
        .filter(|line| line.trim().starts_with("if:"))
        .collect();
    guards == [RELEASE_GUARD]
        && job.lines().any(|line| line == "    needs: build")
        && job.contains("      contents: write")
        && !build.contains("contents: write")
        && !build.contains("gh release")
        && !release.lines().any(|line| {
            line.starts_with("  ") && !line.starts_with("   ") && !line.trim().is_empty()
        })
}

fn actions_are_pinned(text: &str) -> bool {
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses:"))
        .collect();
    !actions.is_empty()
        && actions.iter().all(|action| {
            let Some((_, revision)) = action.trim().split_once('@') else {
                return false;
            };
            let sha = revision.split_whitespace().next().unwrap_or_default();
            sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

#[test]
fn given_workflow_when_checked_then_triggers_targets_and_archives_are_present()
-> std::io::Result<()> {
    let text = workflow()?;
    let triggers = text.split("\npermissions:").next().unwrap();
    for expected in [
        "on:",
        "  push:",
        "    tags: ['v*', 'c-v*']",
        "  workflow_dispatch:",
    ] {
        assert!(triggers.contains(expected), "missing trigger: {expected}");
    }
    assert!(text.contains("permissions:\n  contents: read\n"));
    assert!(text.contains("fail-fast: false"));
    let matrix = text.split("    defaults:\n").next().unwrap();
    let targets: Vec<_> = matrix
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- target: "))
        .collect();
    assert_eq!(targets, TARGETS);

    for expected in [
        "cargo build --offline --locked --release",
        "-p ricemath-fluid-fittings-capi",
        "ricemath_fluidfittings.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
        "merge-multiple: true",
        "capi/tests/smoke.c",
        "tomllib",
        "GITHUB_REF_NAME",
        "test \"$tag_version\" = \"$version\"",
        "test \"$capi_version\" = \"$version\"",
        "test \"${#files[@]}\" -eq \"${#expected[@]}\"",
    ] {
        assert!(
            text.contains(expected),
            "missing archive contract: {expected}"
        );
    }
    assert!(actions_are_pinned(&text));
    assert!(release_is_tag_only(&text));
    Ok(())
}

#[test]
fn given_manual_release_or_missing_pin_when_checked_then_rejected() -> std::io::Result<()> {
    let text = workflow()?;
    assert!(release_is_tag_only(&text));
    for guard in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!release_is_tag_only(&text.replace(RELEASE_GUARD, guard)));
    }
    assert!(actions_are_pinned(&text));
    for line in text
        .lines()
        .filter(|line| line.trim().starts_with("uses:") || line.trim().starts_with("- uses:"))
    {
        let action = line.split('@').next().unwrap();
        assert!(!actions_are_pinned(
            &text.replace(line, &format!("{action}@v1"))
        ));
        assert!(!actions_are_pinned(&text.replace(line, action)));
    }
    Ok(())
}

#[test]
fn given_c_api_document_when_read_then_archives_and_verification_are_explained()
-> std::io::Result<()> {
    let text = read("docs/c-api.md")?;
    for expected in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-fluid-fittings/releases",
        "ricemath-fluid-fittings-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(
            text.contains(expected),
            "missing archive documentation: {expected}"
        );
    }
    for target in TARGETS {
        assert!(text.contains(target));
    }
    Ok(())
}
