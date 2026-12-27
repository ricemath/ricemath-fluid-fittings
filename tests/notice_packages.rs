//! Each compiled package ships the NOTICE and the licence files of the root, and NOTICE holds the
//! licence text of libm under MIT only.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn given_the_npm_build_when_it_copies_files_then_it_copies_notice() {
    let script = read("wasm/build-npm.sh");
    assert!(script.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    let package = read("wasm/js/package.json");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(
            package.contains(&format!("\"{name}\"")),
            "package.json lacks {name}"
        );
    }
}

#[test]
fn given_the_c_release_when_it_packs_files_then_it_copies_notice() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\""));
}

#[test]
fn given_the_wheel_workflow_when_it_builds_then_it_copies_notice_into_python() {
    let workflow = read(".github/workflows/wheels.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}

#[test]
fn given_the_notice_file_when_read_then_libm_is_mit_only() {
    let notice = read("NOTICE");
    assert!(
        notice.contains("5. libm (Rust crate), the only dependency, MIT (its Cargo.toml says so).")
    );
    assert!(!notice.contains("libm (Rust crate), the only dependency, MIT OR Apache-2.0"));
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
}

#[test]
fn given_the_python_copy_when_ignored_then_git_keeps_it_out() {
    let ignore = read(".gitignore");
    assert!(ignore.lines().any(|line| line == "/python/NOTICE"));
}
