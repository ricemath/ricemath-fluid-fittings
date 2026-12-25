//! Contract checks of the optional C uncertainty header and the note text.

use core::{error::Error, ffi::CStr};
use std::{fs, path::PathBuf, process::Command};

use ricemath_fluid_fittings_capi::rm_fluid_fittings_note_text;

type Res = Result<(), Box<dyn Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(relative: &str) -> std::io::Result<String> {
    fs::read_to_string(root().join(relative))
}

const PLAIN: &str = "capi/include/ricemath_fluidfittings.h";
const OPTIONAL: &str = "capi/include/ricemath_fluid_fittings_uncertain.h";

const LAYOUT: &str = r"
#include <stddef.h>
#define CHECK(name, cond) typedef char name[(cond) ? 1 : -1]
CHECK(a1, sizeof(rm_measured) == 16);
CHECK(a2, offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
CHECK(a3, sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
CHECK(a4, sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
CHECK(a5, sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
const char *(*keep)(int32_t) = rm_fluid_fittings_note_text;
";

const OTHER: &str = r"
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
";

fn include_line(header: &str, other: &std::path::Path) -> String {
    if header == "other" {
        format!("#include \"{}\"\n", other.display())
    } else {
        format!("#include \"{}\"\n", root().join(header).display())
    }
}

mod tool_present;
use tool_present::tool_present;

#[cfg(unix)]
fn compile(compiler: &str, std: &str, first: &str, second: &str, tag: &str) -> Res {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let other = dir.join("other_measured.h");
    fs::write(&other, format!("#include <stdint.h>\n{OTHER}"))?;
    let lang = if compiler == "g++" { "c++" } else { "c" };
    let src = dir.join(format!("layout_{tag}.src"));
    let text = format!(
        "{}{}{LAYOUT}",
        include_line(first, &other),
        include_line(second, &other)
    );
    fs::write(&src, text)?;
    let out = Command::new(compiler)
        .args([format!("-std={std}"), "-Wall".into(), "-Wextra".into()])
        .args(["-Werror", "-pedantic", "-x", lang, "-fsyntax-only"])
        .arg(&src)
        .output()?;
    assert!(
        out.status.success(),
        "{compiler} {tag}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[test]
#[cfg(unix)]
fn share_frozen_measured_types() -> Res {
    if !tool_present("gcc", "--version") || !tool_present("g++", "--version") {
        return Ok(());
    }
    for (compiler, std) in [("gcc", "c99"), ("g++", "c++11")] {
        compile(compiler, std, OPTIONAL, "other", &format!("{compiler}_a"))?;
        compile(compiler, std, "other", OPTIONAL, &format!("{compiler}_b"))?;
    }
    Ok(())
}

#[test]
fn decode_uncertainty_notes() {
    let text = |note: i32| -> &'static str {
        // SAFETY: the function returns a pointer to a static nul-terminated text.
        let s = unsafe { CStr::from_ptr(rm_fluid_fittings_note_text(note)) };
        s.to_str().unwrap_or("")
    };
    assert_eq!(text(0), "no issue");
    for position in 0..4_i32 {
        for kind in [1_i32, 2] {
            let note = kind + 256 * (position + 1);
            assert_eq!(note & 255, kind);
            assert_eq!(note / 256 - 1, position);
            assert_eq!(text(note), text(kind));
            assert_ne!(text(note), "no issue");
        }
    }
    assert!(text(1).starts_with("near_limit"));
    assert!(text(2).starts_with("unavailable"));
    assert_eq!(text(9), "unknown note");
    assert_eq!(
        rm_fluid_fittings_note_text(1),
        rm_fluid_fittings_note_text(1 + 256)
    );
}

#[test]
fn preserve_the_plain_abi() -> Res {
    let plain = read(PLAIN)?;
    assert!(!plain.contains("measured") && !plain.contains("note_text"));
    let optional = read(OPTIONAL)?;
    assert!(optional.contains("#include \"ricemath_fluidfittings.h\""));
    for guard in [
        "RM_MEASURED_DEFINED",
        "RM_MEASURED_OUT_DEFINED",
        "RM_MEASURED_F32_DEFINED",
        "RM_MEASURED_OUT_F32_DEFINED",
    ] {
        assert!(optional.contains(&format!("#ifndef {guard}\n#define {guard}\n")));
    }
    assert_eq!(
        optional
            .matches("rm_fluid_fittings_note_text(int32_t")
            .count(),
        1
    );
    Ok(())
}

#[test]
fn package_the_optional_interface() -> Res {
    let workflow = read(".github/workflows/c-release.yml")?;
    for expected in [
        "LIB_UNCERTAIN_HEADER: ricemath_fluid_fittings_uncertain.h",
        "cp capi/include/\"$LIB_UNCERTAIN_HEADER\" \"$package/include/\"",
        "grep -q \"include/$LIB_UNCERTAIN_HEADER\" listing.txt",
    ] {
        assert!(workflow.contains(expected), "missing: {expected}");
    }
    assert!(!read("capi/tests/smoke.c")?.contains("uncertain"));
    Ok(())
}
