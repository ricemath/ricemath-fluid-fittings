//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given the README, when read, then its first line is the crate name only.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-fittings"));
}

// Given the README, when read, then the line after the title starts a plain description.
#[test]
fn description_follows_title() {
    let mut lines = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty());
    let first = lines.next().unwrap_or("");
    assert!(
        first.starts_with("This crate calculates"),
        "first paragraph: {first}"
    );
}

// Given the README, when read, then Install, Example and Citations and licence occur in this order.
#[test]
fn main_headings_in_order() {
    let install = heading_position("## Install");
    let example = heading_position("## Example");
    let citations = heading_position("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
}

// Given the README, when searched, then it has the cargo add install command and the version line.
#[test]
fn install_commands_present() {
    assert!(README.contains("cargo add ricemath-fluid-fittings"));
    assert!(README.contains("ricemath-fluid-fittings = \"0.1\""));
}

// Given the README, when searched, then no text about work on the repository remains.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given the README, when Other languages exists, then it comes after Example and before Citations.
#[test]
fn other_languages_after_example() {
    if let Some(other) = heading_position("## Other languages") {
        assert!(heading_position("## Example") < Some(other));
        assert!(Some(other) < heading_position("## Citations and licence"));
    }
}

// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_header_status_and_link() {
    let section = README
        .split_once("## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map(|(body, _)| body)
        .unwrap_or("");
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let headers: Vec<_> = section.lines().filter(|l| l.starts_with("### ")).collect();
    let expected: Vec<_> = languages.iter().map(|(h, _)| *h).collect();
    assert_eq!(headers, expected);
    for (header, document) in languages {
        let body = section
            .split_once(&format!("{header}\n"))
            .map(|(_, rest)| rest.split("\n### ").next().unwrap_or(""))
            .unwrap_or("");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link"
        );
    }
}
