//! Helpers of the tests: paths, and a develop-mode install of the built module in python3.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The directory of the pyo3 package.
pub(crate) fn package_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The root of the repository.
pub(crate) fn repo_root() -> PathBuf {
    package_dir().join("..").join("..")
}

/// Reads a text file.
pub(crate) fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The built module: `PYO3_NATIVE_MODULE`, or the release build of this package.
fn built_module() -> PathBuf {
    std::env::var_os("PYO3_NATIVE_MODULE").map_or_else(
        || {
            package_dir()
                .join("target")
                .join("release")
                .join("lib_native_pyo3.so")
        },
        PathBuf::from,
    )
}

/// The C library of the ctypes layer: `RICEMATH_FLUID_FITTINGS_LIB`, or the release build.
fn c_library() -> PathBuf {
    std::env::var_os("RICEMATH_FLUID_FITTINGS_LIB").map_or_else(
        || {
            repo_root()
                .join("target")
                .join("release")
                .join("libricemath_fluid_fittings_capi.so")
        },
        PathBuf::from,
    )
}

/// Installs the package in develop mode in a fresh directory: the Python files of
/// `python/pyrmathfluidfittings` and the built module as `_native_pyo3.abi3.so`. Then runs
/// `script` in `python3 -I` with that directory as `sys.argv[1]` and returns its output.
pub(crate) fn run_python(tag: &str, script: &str) -> Result<String, String> {
    let dir = std::env::temp_dir().join(format!("pyo3-test-{tag}-{}", std::process::id()));
    let package = dir.join("pyrmathfluidfittings");
    std::fs::create_dir_all(&package).map_err(|e| format!("{}: {e}", package.display()))?;
    let source = repo_root().join("python").join("pyrmathfluidfittings");
    let entries = std::fs::read_dir(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|x| x == "py") {
            if let Some(name) = path.file_name() {
                std::fs::copy(&path, package.join(name)).map_err(|e| e.to_string())?;
            }
        }
    }
    let module = built_module();
    std::fs::copy(&module, package.join("_native_pyo3.abi3.so"))
        .map_err(|e| format!("{} (build python/pyo3 first): {e}", module.display()))?;
    let output = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(script)
        .arg(&dir)
        .env("RICEMATH_FLUID_FITTINGS_LIB", c_library())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .map_err(|e| format!("python3: {e}"));
    let removed = std::fs::remove_dir_all(&dir).map_err(|e| e.to_string());
    let output = output?;
    removed?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        Ok(stdout)
    } else {
        Err(format!(
            "python3 failed: {stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}
