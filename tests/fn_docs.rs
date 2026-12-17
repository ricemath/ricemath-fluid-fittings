//! Given public Rust functions, enforce the required rustdoc sections.

use std::io::Write;
use std::process::{Command, Stdio};

/// The repository tools need Python. Without it the test skips, with a reason.
fn skip_without_python() -> bool {
    let found = Command::new("python3")
        .arg("-V")
        .output()
        .is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("skipped: python3 is not installed, the repository tools need it");
    }
    !found
}

fn check(source: &str) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; check = runpy.run_path(sys.argv[1])['check_source']; \
             print(*check(sys.stdin.read()), sep='\\n')",
            script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start standard-library checker");
    child
        .stdin
        .take()
        .expect("source input")
        .write_all(source.as_bytes())
        .expect("write source");
    let output = child.wait_with_output().expect("checker completed");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("UTF-8 diagnostics")
}

#[test]
fn given_missing_sections_when_checked_then_report_function_line_and_headings() {
    if skip_without_python() {
        return;
    }
    let output = check("// preface\npub fn bare() {}\n");
    for expected in ["2", "bare", "# Usage", "# Examples", "# See also"] {
        assert!(output.contains(expected), "{output}");
    }
    assert!(!output.contains("# Errors"));
}

#[test]
fn given_result_when_checked_then_require_errors_only_for_return_type() {
    if skip_without_python() {
        return;
    }
    let docs = "/// # Usage\n/// # Examples\n/// # See also\n";
    let output = check(&format!(
        "{docs}#[inline]\npub fn fallible<T>(\n x: T,\n) -> core::result::Result<T, ()> {{ Ok(x) }}"
    ));
    assert!(output.contains("# Errors"), "{output}");
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(!output.contains(heading), "{output}");
    }
    assert_eq!(
        check(&format!("{docs}pub fn input(x: Result<(), ()>) {{}}")).trim(),
        ""
    );
    assert_eq!(
        check(&format!(
            "{docs}/// # Errors\npub fn ok() -> Result<(), ()> {{ Ok(()) }}"
        ))
        .trim(),
        ""
    );
}

#[test]
fn given_result_callback_when_checked_then_errors_section_is_optional() {
    if skip_without_python() {
        return;
    }
    assert_eq!(
        check(
            "/// # Usage\n/// # Examples\n/// # See also\n\
             pub fn callback<F: Fn() -> Result<(), ()>>(f: F) -> bool { true }"
        )
        .trim(),
        ""
    );
}

#[test]
fn given_complete_docs_when_checked_then_ignore_nonitems_and_allow_attributes() {
    if skip_without_python() {
        return;
    }
    let output = check(
        "//! pub fn module_example() {}\n\
         /* outer /* nested */ pub fn comment() {} */\n\
         const TEXT: &str = r###\"pub fn raw_string() {}\"###;\n\
         // pub fn line_comment() {}\n\
         pub(crate) fn internal() {}\n\
         /// # Usage\n/// # Examples\n/// # See also\n\
         #[cfg(\n feature = \"std\"\n)]\n#[must_use]\n\
         pub const fn documented() -> bool { true }\n",
    );
    assert!(output.trim().is_empty(), "{output}");
}

#[test]
fn given_headings_in_example_when_checked_then_they_do_not_count_as_sections() {
    if skip_without_python() {
        return;
    }
    let output = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n\
         pub fn missing() {}\n",
    );
    assert!(output.contains("# Usage"), "{output}");
    assert!(output.contains("# Examples"), "{output}");
    assert!(output.contains("# See also"), "{output}");
}

#[test]
fn given_crate_when_checker_runs_then_all_public_functions_pass() {
    if skip_without_python() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run checker on crate");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_nested_source_missing_docs_when_main_runs_then_exit_one_with_location() {
    if skip_without_python() {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import pathlib, runpy, tempfile; \
             main = runpy.run_path('tools/lint/check_fn_docs.py')['main']; \
             directory = tempfile.TemporaryDirectory(); root = pathlib.Path(directory.name); \
             src = root / 'src' / 'nested'; src.mkdir(parents=True); \
             (src / 'missing.rs').write_text('pub fn missing() {}\\n'); \
             main.__globals__['ROOT'] = root; raise SystemExit(main())",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run checker on nested source");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let diagnostic = String::from_utf8(output.stdout).expect("UTF-8 diagnostic");
    assert!(diagnostic.contains("src/nested/missing.rs:1: missing:"));
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(diagnostic.contains(heading), "{diagnostic}");
    }
}
