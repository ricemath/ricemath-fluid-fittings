//! Coverage test: every function of the C header with a `_u` or `_propagate` form (the `_f32` form counts
//! with its f64 form) has a same-name subprogram in the Ada uncertainty package, or is in `EXCEPTIONS`
//! with a real reason. Reads the header and `ada/src` at run time; no list of functions is stored.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const HEADER: &str = "capi/include/ricemath_fluid_fittings_uncertain.h";

/// Functions that cannot have an Ada uncertainty form, each with its reason (see docs/uncertainty-scope.md).
const EXCEPTIONS: &[(&str, &str)] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Names (lower case, no `rm_fluid_fittings_` prefix, no `_u`/`_propagate`/`_f32` suffix) of the header.
fn header_functions(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        if line.starts_with("#define") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("RM_FF_PROPAGATE(") {
            if let Some(end) = rest.find(')') {
                out.insert(rest[..end].to_string());
            }
            continue;
        }
        let Some(p) = line.find("rm_fluid") else {
            continue;
        };
        let Some(open) = line[p..].find('(') else {
            continue;
        };
        let ident = &line[p..p + open];
        let Some(rest) = ident
            .strip_prefix("rm_fluid_fittings_")
            .or_else(|| ident.strip_prefix("rm_fluidfittings_"))
        else {
            continue;
        };
        let base = if let Some(b) = rest.strip_suffix("_propagate") {
            b
        } else if let Some(b) = rest.strip_suffix("_u") {
            b.strip_suffix("_f32").unwrap_or(b)
        } else {
            continue;
        };
        out.insert(base.to_string());
    }
    out
}

/// Identifiers (lower case) that follow `function` or `procedure` in the uncertainty specs of `ada_dir`.
fn ada_subprograms(ada_dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let src = ada_dir.join("src");
    for entry in fs::read_dir(&src).expect("ada/src readable") {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.contains("uncertain")
            || !path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ads"))
        {
            continue;
        }
        let text = fs::read_to_string(&path)
            .expect("spec readable")
            .to_ascii_lowercase();
        let mut words = text.split(|c: char| !is_ident(c)).filter(|w| !w.is_empty());
        while let Some(w) = words.next() {
            if w == "function" || w == "procedure" {
                if let Some(n) = words.next() {
                    out.insert(n.to_string());
                }
            }
        }
    }
    out
}

/// Ok, or the failure text naming each missing function.
fn check(header: &str, ada_dir: &Path, exceptions: &[(&str, &str)]) -> Result<(), String> {
    let mut problems = Vec::new();
    for (name, reason) in exceptions {
        let r = reason.trim().to_ascii_lowercase();
        if r.len() < 20
            || r.contains("not written yet")
            || r.contains("todo")
            || r.contains("not yet")
        {
            problems.push(format!(
                "exception {name}: reason is not a real reason: {reason:?}"
            ));
        }
    }
    let ada = ada_subprograms(ada_dir);
    for f in header_functions(header) {
        if exceptions.iter().any(|(n, _)| *n == f) {
            continue;
        }
        if !ada.contains(&f) {
            problems.push(format!("function {f} has no Ada form"));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

fn header_text() -> String {
    fs::read_to_string(root().join(HEADER)).expect("header readable")
}

fn copy_ada(dest: &Path) {
    let from = root().join("ada/src");
    fs::create_dir_all(dest.join("src")).expect("mkdir");
    for e in fs::read_dir(from).expect("read ada/src") {
        let p = e.expect("entry").path();
        fs::copy(&p, dest.join("src").join(p.file_name().expect("name"))).expect("copy");
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ada_cov_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn header_has_functions() {
    let f = header_functions(&header_text());
    assert!(f.len() >= 30, "parsed only {}", f.len());
    assert!(
        f.contains("cv_to_kv")
            && f.contains("orifice_expansibility")
            && f.contains("contraction_sudden")
    );
}

#[test]
fn every_function_has_an_ada_form_or_a_reasoned_exception() {
    if let Err(e) = check(&header_text(), &root().join("ada"), EXCEPTIONS) {
        panic!("{e}");
    }
}

#[test]
fn removing_one_ada_form_fails_and_names_it() {
    let dir = temp_dir("remove");
    copy_ada(&dir);
    let spec = dir.join("src/ricemath_fluid_fittings-uncertain.ads");
    let text = fs::read_to_string(&spec).expect("read");
    assert!(text.contains("function Contraction_Sudden"));
    fs::write(
        &spec,
        text.replace(
            "function Contraction_Sudden",
            "function Contraction_Sudden_Removed",
        ),
    )
    .expect("write");
    let err = check(&header_text(), &dir, EXCEPTIONS).expect_err("must fail");
    let _ = fs::remove_dir_all(&dir);
    assert!(
        err.contains("function contraction_sudden has no Ada form"),
        "{err}"
    );
}

#[test]
fn not_written_yet_is_not_a_reason() {
    let r = check(
        &header_text(),
        &root().join("ada"),
        &[("cv_to_kv", "Not written yet")],
    );
    assert!(r.expect_err("must fail").contains("not a real reason"));
}
