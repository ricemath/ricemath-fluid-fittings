//! Tests of `tools/check_uncertain_forms.py`: it passes on the real scope page and header, and
//! fails and names the function when a `_u` or `_propagate` form is removed from a header copy.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(page: &Path, include: &Path) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_uncertain_forms.py"))
        .arg(page)
        .arg(include)
        .output()
        .expect("python3 runs")
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ffit_forms_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn header_copy(dir: &Path, drop: &str) -> PathBuf {
    let include = dir.join("include");
    fs::create_dir_all(&include).expect("include dir");
    for entry in fs::read_dir(root().join("capi/include")).expect("read include") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("header text");
        let kept: Vec<&str> = text.lines().filter(|l| !l.contains(drop)).collect();
        fs::write(
            include.join(path.file_name().expect("name")),
            kept.join("\n"),
        )
        .expect("write");
    }
    include
}

fn page() -> PathBuf {
    root().join("docs/uncertainty-scope.md")
}

#[test]
fn passes_on_real_files() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run(&page(), &root().join("capi/include"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn fails_and_names_function_when_u_form_removed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp("u");
    let include = header_copy(&dir, "rm_fluid_fittings_bend_miter_u(");
    let out = run(&page(), &include);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    assert!(text.contains("bend_miter_u"), "{text}");
}

#[test]
fn fails_and_names_function_when_propagate_form_removed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp("p");
    let include = header_copy(&dir, "RM_FF_PROPAGATE(diffuser_curved)");
    let out = run(&page(), &include);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    assert!(text.contains("diffuser_curved_propagate"), "{text}");
}

#[test]
fn out_of_scope_function_without_form_does_not_fail() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = temp("o");
    let include = dir.join("include");
    fs::create_dir_all(&include).expect("include dir");
    fs::write(include.join("a.h"), "int x;\n").expect("header");
    let page = dir.join("scope.md");
    fs::write(
        &page,
        "| `exit_normal` | out of scope | constant helper | none | `src/e.rs` |\n",
    )
    .expect("page");
    let out = run(&page, &include);
    let _ = fs::remove_dir_all(&dir);
    assert!(out.status.success());
}

#[test]
fn repo_header_unchanged_by_checks() {
    if !tool_present("python3", "--version") {
        return;
    }
    let before =
        fs::read(root().join("capi/include/ricemath_fluid_fittings_uncertain.h")).expect("read");
    let _ = run(&page(), &root().join("capi/include"));
    let after =
        fs::read(root().join("capi/include/ricemath_fluid_fittings_uncertain.h")).expect("read");
    assert_eq!(before, after);
}
