//! Checks of the COBOL measured (-U) entries: coverage of the generated copybook, the order and
//! content of the user guidance, and, when `cobc` is present, the example program that tests the
//! note handling (compiled against the C library and run).

use std::path::PathBuf;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const HEADER: &str = include_str!("../capi/include/ricemath_fluid_fittings_uncertain.h");
const PROC: &str = include_str!("../cobol/copy/RMFFUNC.cpy");
const DATA: &str = include_str!("../cobol/copy/RMFFUDAT.cpy");
const README: &str = include_str!("../cobol/README.md");
const EXAMPLE: &str = include_str!("../cobol/examples/uncertain.cob");
const EXPECTED: &str = include_str!("../cobol/examples/uncertain.expected");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");

/// Names with a `_propagate` export in the uncertainty header.
fn propagated() -> Vec<String> {
    let mut names = Vec::new();
    for line in HEADER.lines() {
        if let Some(rest) = line.strip_prefix("RM_FF_PROPAGATE(") {
            names.extend(rest.split(')').next().map(str::to_owned));
        } else if let Some(rest) = line.strip_prefix("int32_t rm_fluidfittings_") {
            if let Some((name, _)) = rest.split_once("_propagate(") {
                names.push(name.to_owned());
            }
        }
    }
    names
}

#[test]
fn given_the_c_exports_when_the_copybook_is_read_then_each_has_a_u_entry_with_arrays_by_reference()
{
    let names = propagated();
    assert!(names.len() >= 30, "{names:?}");
    for name in &names {
        let para = format!("\n{}-U.\n", name.replace('_', "-").to_uppercase());
        assert!(PROC.contains(&para), "{name}: paragraph");
        let call = format!("CALL \"rm_fluidfittings_{name}_propagate\" USING");
        assert!(PROC.contains(&call), "{name}: call");
    }
    assert!(PROC.contains("BY REFERENCE RM-U-X(1) BY REFERENCE RM-U-S(1)"));
    assert!(PROC.contains("NOTE-TEXT-U."));
    assert!(PROC.contains("rm_fluid_fittings_note_text"));
    assert!(DATA.contains("RM-U-GRAD"));
}

#[test]
fn given_the_scope_when_compared_then_every_in_scope_function_has_a_u_entry() {
    let names = propagated();
    for line in SCOPE.lines().filter(|l| l.contains("| in scope |")) {
        let cell = line
            .split('|')
            .nth(1)
            .unwrap_or_default()
            .trim()
            .trim_matches('`');
        if cell.ends_with("_u") || cell.ends_with("_propagate") {
            continue;
        }
        assert!(names.iter().any(|n| n == cell), "{cell} has no -U entry");
    }
}

#[test]
fn given_the_guidance_when_read_then_plain_comes_first_and_the_measured_section_follows() {
    let plain = README.find("## Plain calls").expect("plain section");
    let measured = README.find("## Measured calls").expect("measured section");
    assert!(plain < measured);
    let head = &README[..measured];
    assert!(!head.to_lowercase().contains("uncertain"));
    assert!(README[measured..].contains("plain calls do not change"));
    assert!(README[measured..].contains("near_limit"));
    assert!(README[measured..].contains("-U"));
}

#[test]
fn given_the_plain_dispatcher_when_the_u_entries_exist_then_it_is_unchanged_in_kind() {
    assert!(EXAMPLE.contains("COPY RMFFUNC."));
    assert!(include_str!("../cobol/src/RMFFDISP.cob").contains("RMFFDISP"));
}

#[test]
#[cfg(unix)]
fn given_cobc_when_the_example_runs_then_notes_and_errors_show_as_expected() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !tool_present("cobc", "--version") {
        return;
    }
    let build = Command::new("cargo")
        .args(["build", "--offline", "-p", "ricemath-fluid-fittings-capi"])
        .current_dir(&root)
        .status()
        .expect("cargo");
    assert!(build.success());
    let lib = root.join("target/debug");
    let out_dir = root.join("target/cobol");
    std::fs::create_dir_all(&out_dir).expect("dir");
    let exe = out_dir.join("uncertain_example");
    let rpath = format!("-Wl,-rpath,{}", lib.display());
    let compiled = Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call", "-I", "cobol/copy", "-o"])
        .arg(&exe)
        .arg("cobol/examples/uncertain.cob")
        .arg("-L")
        .arg(&lib)
        .args(["-l", "ricemath_fluid_fittings_capi", "-A", &rpath])
        .current_dir(&root)
        .output()
        .expect("cobc");
    assert!(compiled.status.success(), "{compiled:?}");
    let run = Command::new(&exe).current_dir(&root).output().expect("run");
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED);
}
