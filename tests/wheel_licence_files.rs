//! Given the wheel workflow, when a step runs `maturin build` then it stages the licence files first,
//! and when a job builds wheels then it checks them before the upload. A copy with the call removed
//! is refused.

use std::fs;
use std::path::Path;

const WORKFLOW: &str = ".github/workflows/wheels.yml";
const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The (name, text) of each job: a job name is a line with exactly two spaces before it.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let name = line
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '))
            .and_then(|rest| rest.strip_suffix(':'))
            .filter(|rest| {
                !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            });
        if let Some(name) = name {
            found.push((name.to_string(), String::new()));
        } else if let Some((_, body)) = found.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    found
}

/// The text of each step of a job: a step starts at a line `      - `.
fn steps(job: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in job.lines() {
        if line.starts_with("      - ") {
            out.push(String::new());
        }
        if let Some(step) = out.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    out
}

fn first_line(step: &str) -> &str {
    step.lines().next().unwrap_or("")
}

/// Steps with `maturin build` that do not call the stage script before it, in the same step.
fn unstaged_builds(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (job_name, job) in jobs(text) {
        for step in steps(&job) {
            if let Some(build) = step.find("maturin build") {
                let staged = step.find(STAGE).is_some_and(|at| at < build);
                if !staged {
                    bad.push(format!("{job_name}: {}", first_line(&step)));
                }
            }
        }
    }
    bad
}

/// Jobs that build wheels without a call of the check between the last build and the upload.
fn unchecked_jobs(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (name, job) in jobs(text) {
        let Some(build_end) = job.rfind("maturin build") else {
            continue;
        };
        let upload = job.find("upload-artifact").unwrap_or(0);
        let checked = job
            .match_indices(CHECK)
            .any(|(at, _)| at > build_end && at < upload);
        if !checked {
            bad.push(name);
        }
    }
    bad
}

#[test]
fn given_the_wheel_workflow_when_a_step_builds_a_wheel_then_it_stages_the_licences_first() {
    let text = read(WORKFLOW);
    assert!(
        unstaged_builds(&text).is_empty(),
        "{:?}",
        unstaged_builds(&text)
    );
    let builds = jobs(&text)
        .iter()
        .flat_map(|(_, job)| steps(job))
        .filter(|step| step.contains("maturin build"))
        .count();
    assert_eq!(builds, 3, "linux image, macOS and Windows, free-threaded");
}

#[test]
fn given_the_wheel_workflow_when_a_wheel_job_ends_then_it_checks_the_wheels_before_the_upload() {
    let text = read(WORKFLOW);
    assert!(
        unchecked_jobs(&text).is_empty(),
        "{:?}",
        unchecked_jobs(&text)
    );
    let built: Vec<String> = jobs(&text)
        .into_iter()
        .filter(|(_, job)| job.contains("maturin build"))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(built, ["wheels", "freethreaded"]);
}

#[test]
fn given_a_copy_without_the_stage_call_when_it_is_checked_then_it_is_refused() {
    let text = read(WORKFLOW);
    let copy = text.replace(&format!("bash {STAGE}\n"), "");
    assert!(
        copy.len() < text.len(),
        "the copy must differ from the workflow"
    );
    assert_ne!(
        unstaged_builds(&copy),
        Vec::<String>::new(),
        "the copy must be refused"
    );
}

#[test]
fn given_a_copy_without_the_check_call_when_it_is_checked_then_it_is_refused() {
    let text = read(WORKFLOW);
    let copy = text.replace(CHECK, "tools/python/other.py");
    assert_ne!(
        unchecked_jobs(&copy),
        Vec::<String>::new(),
        "the copy must be refused"
    );
}

#[test]
fn given_the_gate_when_it_builds_the_wheel_then_it_stages_the_licences_and_checks_the_wheel() {
    let gate = read("tools/gate.sh");
    let build = gate
        .find("maturin build --release --locked --offline")
        .expect("gate wheel build");
    let stage = gate
        .find(&format!("bash {STAGE}"))
        .expect("gate stage call");
    let check = gate
        .find(&format!("python3 -I {CHECK}"))
        .expect("gate check call");
    assert!(stage < build && build < check);
}
