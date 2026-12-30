//! Tests of `tools/bibliography.py` on a small sample in `tests/bibliography/sample/`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn tool(mode: &str, root: &Path) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(mode)
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A fresh copy of the sample, already written by `--write`.
fn sample(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("bibliography-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/sample"),
        &root,
    );
    assert!(tool("--write", &root).0);
    root
}

fn edit(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{file} has no {from:?}");
    fs::write(path, text.replace(from, to)).unwrap();
}

fn fails_with(name: &str, file: &str, from: &str, to: &str, word: &str) {
    let root = sample(name);
    assert!(
        tool("--check", &root).0,
        "the sample is green before the edit"
    );
    edit(&root, file, from, to);
    let (ok, err) = tool("--check", &root);
    assert!(!ok, "the check must fail");
    assert!(err.contains(word), "message {err:?} lacks {word:?}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_repository_passes_its_own_check() {
    // A copy, so that the joined files exist also in a clone where `parts.py --write` never ran.
    let from = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = std::env::temp_dir().join(format!(
        "bibliography-test-{}-repository",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    for folder in ["docs", "src", "tools"] {
        copy_dir(&from.join(folder), &root.join(folder));
    }
    let joined = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/parts.py"))
        .arg("--write")
        .output()
        .expect("python3 runs");
    assert!(joined.status.success(), "{joined:?}");
    let (ok, err) = tool("--check", &root);
    assert!(ok, "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_new_public_function_with_no_entry_is_named() {
    fails_with(
        "new",
        "src/basis.rs",
        "/// Doc of beta.",
        "/// Doc of gamma.\npub fn gamma() -> f64 {\n    3.0\n}\n\n/// Doc of beta.",
        "gamma: no entry",
    );
}

#[test]
fn a_gap_name_that_is_not_in_first_gaps_fails() {
    fails_with(
        "gap",
        "docs/missing-citations.txt",
        "beta\tnot read\n",
        "beta\tnot read\nalpha\tx\n",
        "alpha",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let root = sample("complete");
    edit(
        &root,
        "docs/bibliography/first-gaps.txt",
        "beta\n",
        "beta\nalpha\n",
    );
    edit(
        &root,
        "docs/missing-citations.txt",
        "beta\tnot read\n",
        "beta\tnot read\nalpha\tx\n",
    );
    let (ok, err) = tool("--check", &root);
    assert!(!ok, "the check must fail");
    assert!(err.contains("alpha: complete, so remove it"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_incomplete_function_outside_the_gap_list_fails() {
    fails_with(
        "incomplete",
        "docs/missing-citations.txt",
        "beta\tnot read\n",
        "",
        "beta",
    );
}

#[test]
fn an_entry_for_a_name_not_in_src_fails() {
    fails_with(
        "nosrc",
        "docs/bibliography/functions.toml",
        "[\"beta\"]",
        "[\"delta\"]",
        "delta: does not exist",
    );
}

#[test]
fn a_ref_with_no_work_fails() {
    fails_with(
        "nowork",
        "docs/bibliography/functions.toml",
        "work = \"smith2000\"\nlocator = \"eq. 1\"",
        "work = \"nobody1999\"\nlocator = \"eq. 1\"",
        "names no work",
    );
}

#[test]
fn a_via_ref_without_via_fails() {
    fails_with(
        "via",
        "docs/bibliography/functions.toml",
        "read = \"direct\"",
        "read = \"via\"",
        "via",
    );
}

#[test]
fn a_missing_heading_fails() {
    fails_with(
        "heading",
        "docs/methods/basis.md",
        "## alpha",
        "## other",
        "alpha: method section missing",
    );
}

#[test]
fn a_direct_ref_with_no_locator_fails() {
    fails_with(
        "locator",
        "docs/bibliography/functions.toml",
        "locator = \"eq. 1\"",
        "locator = \"missing\"",
        "needs a locator",
    );
}

#[test]
fn a_written_file_that_differs_fails() {
    fails_with(
        "differs",
        "src/basis.rs",
        "Smith",
        "Jones",
        "differs from `--write`",
    );
}

#[test]
fn a_made_file_is_written_and_not_compared() {
    let root = sample("made");
    edit(&root, "docs/bibliography/works.bib", "Smith", "Jones");
    fs::remove_file(root.join("docs/pages/bibliography.md")).unwrap();
    assert!(tool("--check", &root).0, "the made files are not compared");
    assert!(root.join("docs/pages/bibliography.md").is_file());
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).unwrap();
    assert!(bib.contains("Smith"), "the check writes works.bib again");
    let _ = fs::remove_dir_all(&root);
}
