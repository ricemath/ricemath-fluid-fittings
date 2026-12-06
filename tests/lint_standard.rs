//! Given lint standard v1, verify its checker and suppression accounting.

use std::io::Write;
use std::process::{Command, Stdio};

fn inspect(source: &str) -> String {
    let mut child = Command::new("python3")
        .args([
            "-I", "-c",
            "import runpy, sys; namespace = runpy.run_path('tools/lint/check_lints.py'); \
             faults = []; count = namespace['rust_exceptions'](sys.stdin.read(), 'probe.rs', faults); \
             print(count); print(*faults, sep='\\n')",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start lint checker");
    child
        .stdin
        .take()
        .expect("source input")
        .write_all(source.as_bytes())
        .expect("write source");
    let output = child.wait_with_output().expect("lint checker completed");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("UTF-8 diagnostics")
}

#[test]
fn given_reason_with_lint_syntax_when_checked_then_only_real_lints_count() {
    let output = inspect(r#"#[expect(dead_code, reason = "allow(x), expect(y) describe syntax")]"#);
    assert_eq!(output.trim(), "1");
}

#[test]
fn given_nested_comments_and_strings_when_checked_then_ignore_fake_attributes() {
    let output = inspect(
        r####"
        /* outer /* inner */ #[allow(dead_code)] */
        const TEXT: &str = r###"#[allow(dead_code)]"###;
        const OTHER: &str = "#[expect(dead_code)]";
        // #[allow(dead_code)]
        #[expect(dead_code, unused_imports, reason = "documented exception")]
    "####,
    );
    assert_eq!(output.trim(), "2");
}

#[test]
fn given_conditional_allow_when_checked_then_report_forbidden_attribute() {
    let output = inspect("#[cfg_attr(test, allow(dead_code))]");
    assert!(
        output.contains("probe.rs: allow attribute is forbidden"),
        "{output}"
    );
}

#[test]
fn given_expect_without_reason_when_checked_then_report_missing_reason() {
    let output = inspect("#![expect(dead_code)]");
    assert!(
        output.contains("probe.rs: expect attribute needs a reason string"),
        "{output}"
    );
}

#[test]
fn given_repository_when_standard_and_mutation_checks_run_then_both_pass() {
    for arguments in [
        vec!["-I", "tools/lint/check_lints.py"],
        vec!["-I", "tools/lint/check_lints.py", "--self-test"],
    ] {
        let output = Command::new("python3")
            .args(arguments)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .expect("run lint standard checks");
        assert!(output.status.success(), "{output:?}");
        let message = String::from_utf8(output.stdout).expect("UTF-8 checker result");
        assert!(message.starts_with("lint standard v1: ok, "), "{message}");
    }
}

#[test]
fn given_validation_report_when_checked_then_no_lint_exceptions_remain() {
    let output = inspect(include_str!("../examples/validation_report.rs"));
    assert_eq!(output.trim(), "0");
}
