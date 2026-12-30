//! Given the release workflows, when they are read, then each program a job calls is installed in that
//! job, each `LIB_` name is defined, and the tag check of the CPAN workflow compares the tag with the
//! tarball. The unpacked crate file has no `.github/`: then the test prints a message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows here: skipped");
        None
    }
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// (job name, steps) of a workflow; a step starts at a line with six spaces and a dash.
fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut found: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let name = line
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '))
            .and_then(|rest| rest.strip_suffix(':'));
        if let Some(name) = name {
            found.push((name.to_string(), Vec::new()));
        } else if let Some((_, steps)) = found.last_mut() {
            if line.starts_with("      - ") {
                steps.push(String::new());
            }
            if let Some(step) = steps.last_mut() {
                step.push_str(line);
                step.push('\n');
            }
        }
    }
    found
}

/// The first step (index) of a job whose text satisfies `test`.
fn first(steps: &[String], test: impl Fn(&str) -> bool) -> Option<usize> {
    steps.iter().position(|step| test(step))
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let starts = bytes[i..i + 4] == ['L', 'I', 'B', '_']
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_'));
        if starts {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_uppercase() || bytes[j] == '_') {
                j += 1;
            }
            names.push(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

fn workflow_files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("workflow folder")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        })
        .collect();
    names.sort();
    names
}

#[test]
fn each_lib_name_used_is_defined() {
    let Some(dir) = workflows_dir() else { return };
    for file in workflow_files(&dir) {
        let text = read(&dir, &file);
        let defined: Vec<String> = text
            .lines()
            .filter_map(|line| {
                let line = line.trim_start();
                let (key, _) = line.split_once(':')?;
                key.starts_with("LIB_").then(|| key.to_string())
            })
            .collect();
        for name in lib_names(&text) {
            assert!(
                defined.contains(&name),
                "{file}: {name} is used and not defined"
            );
        }
    }
}

#[test]
fn each_tool_is_installed_before_its_first_use() {
    let Some(dir) = workflows_dir() else { return };
    for file in workflow_files(&dir) {
        for (job, steps) in jobs(&read(&dir, &file)) {
            if let Some(use_at) = first(&steps, |s| s.contains("cpanm --notest")) {
                let at = first(&steps, |s| {
                    s.contains("install -y cpanminus")
                        && s.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"")
                })
                .unwrap_or_else(|| panic!("{file} {job}: cpanm is not installed"));
                assert!(at < use_at, "{file} {job}: cpanm installed too late");
            }
            if let Some(use_at) = first(&steps, |s| s.contains("pytest -q")) {
                let at = first(&steps, |s| {
                    s.contains("pip install") && s.contains("pytest")
                })
                .unwrap_or_else(|| panic!("{file} {job}: pytest is not installed"));
                assert!(at <= use_at, "{file} {job}: pytest installed too late");
            }
            let java = first(&steps, |s| {
                ["javac ", "java --", "mvn "].iter().any(|p| s.contains(p)) && !s.contains("uses:")
            });
            if let Some(use_at) = java {
                let at = first(&steps, |s| s.contains("actions/setup-java@"))
                    .unwrap_or_else(|| panic!("{file} {job}: no setup-java step"));
                assert!(at < use_at, "{file} {job}: setup-java too late");
            }
        }
    }
    let maven = read(&dir, "maven.yml");
    assert!(
        !maven.contains("JAVA_HOME_25"),
        "maven.yml: a named JDK variable is left"
    );
}

/// The `run:` text of the tag check step.
fn tag_check_script(text: &str) -> String {
    let start = text
        .find("name: Check the tag matches the tarball version")
        .expect("tag check step");
    let rest = &text[start..];
    let run = rest.find("run: |\n").expect("run text") + "run: |\n".len();
    rest[run..]
        .lines()
        .take_while(|line| line.starts_with("          "))
        .map(|line| &line[10..])
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_tag_check(script: &str, tag: &str, tarball: &str) -> bool {
    let root =
        std::env::temp_dir().join(format!("tagcheck-{}-{tag}-{tarball}", std::process::id()));
    fs::create_dir_all(root.join("dist")).expect("make folder");
    fs::write(root.join("dist").join(tarball), "").expect("empty tarball");
    let status = Command::new("bash")
        .args(["-c", script])
        .current_dir(&root)
        .env("REF_NAME", tag)
        .env("GITHUB_OUTPUT", root.join("out"))
        .output();
    let ok = status.map(|out| out.status.success());
    let _ = fs::remove_dir_all(&root);
    ok.expect("bash runs")
}

#[test]
fn tag_check_compares_both_sides_without_v() {
    let Some(dir) = workflows_dir() else { return };
    let script = tag_check_script(&read(&dir, "cpan.yml"));
    for tarball in [
        "Math-RiceMath-FluidFittings-v0.2.0.tar.gz",
        "Math-RiceMath-FluidFittings-0.2.0.tar.gz",
    ] {
        assert!(
            run_tag_check(&script, "v0.2.0", tarball),
            "v0.2.0 / {tarball}"
        );
        assert!(
            run_tag_check(&script, "perl-v0.2.0", tarball),
            "perl-v0.2.0 / {tarball}"
        );
        assert!(
            !run_tag_check(&script, "v0.2.1", tarball),
            "v0.2.1 / {tarball}"
        );
    }
}
