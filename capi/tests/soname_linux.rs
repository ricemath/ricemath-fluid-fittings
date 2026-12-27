//! Linux only: the shared library has the SONAME `lib<name>.so`, and a program linked with its full path
//! records only the short name (so it does not look for the build folder when it starts).
#![cfg(target_os = "linux")]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const SHORT_NAME: &str = "libricemath_fluid_fittings_capi.so";

/// The target folder that holds this test binary: target/<profile>/deps/<test> -> target.
fn target_dir() -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    exe.parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| "no target folder above the test binary".to_owned())
}

/// Builds the shared library with the same target folder and returns its path.
fn built_shared_library() -> Result<PathBuf, String> {
    let target = target_dir()?;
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
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("cargo build of the C library failed".to_owned());
    }
    let path = target.join("debug").join(SHORT_NAME);
    if !path.exists() {
        return Err(format!("missing {}", path.display()));
    }
    Ok(path)
}

/// The `DT_SONAME` and `DT_NEEDED` entries of an ELF file, read with readelf -d.
fn dynamic_names(path: &Path) -> Result<(Option<String>, Vec<String>), String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut soname = None;
    let mut needed = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.split("Library soname: [").nth(1) {
            soname = rest.split(']').next().map(str::to_owned);
        } else if line.contains("(NEEDED)") {
            if let Some(name) = line
                .split("Shared library: [")
                .nth(1)
                .and_then(|rest| rest.split(']').next())
            {
                needed.push(name.to_owned());
            }
        }
    }
    Ok((soname, needed))
}

#[test]
fn given_linux_build_when_soname_read_then_it_is_the_short_name() -> Result<(), String> {
    let lib = built_shared_library()?;
    let (soname, _) = dynamic_names(&lib)?;
    assert_eq!(soname.as_deref(), Some(SHORT_NAME));
    Ok(())
}

#[test]
fn given_program_linked_by_full_path_when_needed_read_then_only_the_short_name_is_recorded()
-> Result<(), String> {
    let lib = built_shared_library()?;
    let dir = env::temp_dir().join(format!("ricemath-soname-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let source = dir.join("probe.c");
    fs::write(
        &source,
        "#include \"ricemath_fluidfittings.h\"\n\
         int main(void) { double out = 0.0; rm_fluidfittings_cv_to_kv(1.0, &out, 0); return 0; }\n",
    )
    .map_err(|e| e.to_string())?;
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
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("linking the probe failed".to_owned());
    }
    let names = dynamic_names(&program);
    let _ = fs::remove_dir_all(&dir);
    let (_, needed) = names?;
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "a NEEDED entry has a folder: {needed:?}"
    );
    Ok(())
}
