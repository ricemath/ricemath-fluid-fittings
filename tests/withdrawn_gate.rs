//! Tests of `tools/check_withdrawn.py`: it passes on the real list and fails and names the
//! function when a source copy lacks the marker or the function.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(list: &std::path::Path, src: &std::path::Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_withdrawn.py"))
        .arg(list)
        .arg(src)
        .output()
        .expect("python3 runs")
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ffit_wd_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn passes_on_real_files() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run(&root().join("docs/withdrawn.txt"), &root().join("src"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn fails_and_names_function_without_marker() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp("marker");
    let src = dir.join("src");
    fs::create_dir_all(&src).expect("src dir");
    fs::write(
        src.join("a.rs"),
        "/// Plain doc.\npub fn old_fn<T>(x: T) {}\n",
    )
    .expect("write");
    let list = dir.join("list.txt");
    fs::write(&list, "old_fn\tno source\n").expect("write");
    let out = run(&list, &src);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("old_fn"));
}

#[test]
fn fails_and_names_function_missing_from_src() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp("missing");
    let src = dir.join("src");
    fs::create_dir_all(&src).expect("src dir");
    fs::write(src.join("a.rs"), "pub fn other<T>(x: T) {}\n").expect("write");
    let list = dir.join("list.txt");
    fs::write(&list, "gone_fn\tno source\n").expect("write");
    let out = run(&list, &src);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("gone_fn"));
}

#[test]
fn passes_on_marked_function() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp("ok");
    let src = dir.join("src");
    fs::create_dir_all(&src).expect("src dir");
    fs::write(
        src.join("a.rs"),
        "// Closed.\n/// Withdrawn: reason; see docs/WITHDRAWN.md.\n///\n/// More.\npub fn old_fn<T>(x: T) {}\n",
    )
    .expect("write");
    let list = dir.join("list.txt");
    fs::write(&list, "old_fn\tno source\n").expect("write");
    let out = run(&list, &src);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
