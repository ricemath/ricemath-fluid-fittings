//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name (so it does not look for the build folder when it starts).
#![cfg(target_os = "linux")]

use std::{env, fs, path::PathBuf, process::Command};

const SHORT_NAME: &str = "libricemath_fluid_fittings_capi.so";

/// The target folder that holds this test binary: target/<profile>/deps/<test> -> target.
fn target_dir() -> PathBuf {
    let exe = env::current_exe().expect("test binary path");
    exe.parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .expect("target folder")
        .to_path_buf()
}

/// Builds the shared library with the same target folder and returns its path.
fn built_shared_library() -> PathBuf {
    let target = target_dir();
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "-p",
            "ricemath-fluid-fittings-capi",
            "--lib",
        ])
        .arg("--target-dir")
        .arg(&target)
        .status()
        .expect("run cargo build");
    assert!(status.success(), "cargo build of the C library failed");
    let profile = target.join("debug");
    let path = profile.join(SHORT_NAME);
    assert!(path.exists(), "missing {}", path.display());
    path
}

/// The DT_NEEDED and DT_SONAME entries of an ELF file, read with readelf -d.
fn dynamic_names(path: &PathBuf) -> (Option<String>, Vec<String>) {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf -d");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut soname = None;
    let mut needed = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.split("Library soname: [").nth(1) {
            soname = rest.split(']').next().map(str::to_owned);
        } else if line.contains("(NEEDED)") {
            if let Some(rest) = line.split("Shared library: [").nth(1) {
                if let Some(name) = rest.split(']').next() {
                    needed.push(name.to_owned());
                }
            }
        }
    }
    (soname, needed)
}

#[test]
fn given_linux_build_when_soname_read_then_it_is_the_short_name() {
    let lib = built_shared_library();
    let (soname, _) = dynamic_names(&lib);
    assert_eq!(soname.as_deref(), Some(SHORT_NAME));
}

#[test]
fn given_program_linked_by_full_path_when_needed_read_then_only_the_short_name_is_recorded() {
    let lib = built_shared_library();
    let dir = env::temp_dir().join(format!("ricemath-soname-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp folder");
    let source = dir.join("probe.c");
    fs::write(
        &source,
        "#include \"ricemath_fluidfittings.h\"\n\
         int main(void) { double out = 0.0; rm_fluidfittings_cv_to_kv(1.0, &out, 0); return 0; }\n",
    )
    .expect("write probe");
    let program = dir.join("probe");
    let header_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(&header_dir)
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&program)
        .status()
        .expect("run cc");
    assert!(status.success(), "linking the probe failed");
    let (_, needed) = dynamic_names(&program);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "a NEEDED entry has a folder: {needed:?}"
    );
}
