#![cfg(unix)]
//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a false
//! linter. The crate package has no tools/ folder: then each test prints one line and ends.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn script() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("lint script test: skipped, tools/ is not in this package");
        return None;
    }
    let script = root.join("tools/lint.sh");
    assert!(script.is_file(), "tools/lint.sh is missing");
    Some(script)
}

fn run(dir: &Path, args: &[&str], cwd: &Path, path: &str) -> Output {
    Command::new("sh")
        .arg(dir)
        .args(args)
        .current_dir(cwd)
        .env("PATH", path)
        .env("HOME", cwd)
        .output()
        .expect("command runs")
}

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(repo)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A repository with tools/lint.sh, the folders go/ and perl/, and a PATH whose linters are false.
fn setup(name: &str, linter_ok: bool) -> Option<(PathBuf, PathBuf, String)> {
    let script = script()?;
    if Command::new("git")
        .arg("--version")
        .output()
        .map_or(true, |o| !o.status.success())
    {
        println!("lint script test: skipped, git is not installed");
        return None;
    }
    let repo = std::env::temp_dir().join(format!("lint-script-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(repo.join("tools")).expect("tools dir");
    fs::create_dir_all(repo.join("go")).expect("go dir");
    fs::create_dir_all(repo.join("perl/lib")).expect("perl dir");
    fs::copy(&script, repo.join("tools/lint.sh")).expect("copy script");
    fs::write(repo.join("perl/lib/A.pm"), "1;\n").expect("perl file");
    let bin = repo.join("fake-bin");
    fs::create_dir_all(&bin).expect("bin dir");
    for tool in ["gofmt", "go", "golangci-lint", "perlcritic", "podchecker"] {
        let body = if linter_ok {
            "exit 0"
        } else {
            "echo finding; exit 1"
        };
        let file = bin.join(tool);
        fs::write(&file, format!("#!/bin/sh\n{body}\n")).expect("fake tool");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).expect("mode");
    }
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let path = format!("{}:/usr/bin:/bin", bin.display());
    Some((repo.clone(), repo.join("tools/lint.sh"), path))
}

#[test]
fn clean_branch_names_no_language() {
    let Some((repo, lint, path)) = setup("clean", true) else {
        return;
    };
    let out = run(&lint, &[], &repo, &path);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(
        !text.contains("lint: go") && !text.contains("lint: perl"),
        "{text}"
    );
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((repo, lint, path)) = setup("one", true) else {
        return;
    };
    fs::write(repo.join("go/b.go"), "package a\n").expect("new file");
    let out = run(&lint, &[], &repo, &path);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("lint: go is done"), "{text}");
    assert!(!text.contains("lint: perl"), "{text}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some((repo, lint, path)) = setup("red", false) else {
        return;
    };
    fs::write(repo.join("perl/lib/B.pm"), "1;\n").expect("new file");
    let out = run(&lint, &[], &repo, &path);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some((repo, lint, _)) = setup("missing", true) else {
        return;
    };
    let out = run(&lint, &["perl"], &repo, "/usr/bin:/bin");
    assert_eq!(out.status.code(), Some(1));
}
