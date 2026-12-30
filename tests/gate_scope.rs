// Runs the self-test of tools/gate_scope.py, the program that leaves out the gate steps of the
// languages that a review does not touch. The crate package has no tools/ folder, so the test
// passes with a message when python3 or the program is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("gate_scope self-test: skipped, tools/gate_scope.py is not in this package");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.map(|out| !out.status.success()).unwrap_or(true) {
        println!("gate_scope self-test: skipped, python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
