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

// Given the README, when read, then the Languages line follows the title and then comes a plain description.
#[test]
fn description_follows_title() {
    let mut lines = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty());
    let languages = lines.next().unwrap_or("");
    assert!(languages.starts_with("**Languages:**"), "line: {languages}");
    let first = lines.next().unwrap_or("");
    assert!(
        first.starts_with("This library is a set"),
        "first paragraph: {first}"
    );
}

// Given the README, when read, then the Languages line and the description come before Install.
#[test]
fn languages_and_description_before_install() {
    let languages = README.find("**Languages:**");
    let description = README.find("This library is a set of small calculations");
    let install = README.find("\n## Install");
    assert!(languages.is_some() && description.is_some() && install.is_some());
    assert!(languages < description && description < install);
}

// Given the README, when read, then its main headings occur in this order.
#[test]
fn main_headings_in_order() {
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let positions: Vec<_> = headings.iter().map(|h| heading_position(h)).collect();
    assert!(positions.iter().all(Option::is_some), "{positions:?}");
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
}

// Given the README, when read, then each function section has all seven parts.
#[test]
fn each_function_section_has_all_parts() {
    let functions = README
        .split_once("\n## Functions\n")
        .and_then(|(_, rest)| rest.split_once("\n## Errors\n"))
        .map_or("", |(body, _)| body);
    let sections: Vec<_> = functions.split("\n### `").skip(1).collect();
    assert_eq!(sections.len(), 38);
    for section in sections {
        for part in [
            "- **In plain words:** ",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:** ",
        ] {
            assert!(section.contains(part), "{part} missing in {section:.40}");
        }
    }
}

// Given the README, when read, then release notes have dates, a CHANGELOG link, and the footer follows Help.
#[test]
fn release_notes_and_footer() {
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("### 0.1.0 (2026-12-08)"));
    assert!(README.contains("/blob/main/CHANGELOG.md"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence") && README.contains("Apache Licence 2.0"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(heading_position("## Help") < README.lines().position(|l| l == "---"));
}

// Given the README, when searched, then no progress table remains and the old sections are gone.
#[test]
fn no_progress_table_and_no_old_sections() {
    assert!(!README.contains("## Other languages"));
    assert!(!README.contains("not yet published"));
    assert!(!README.contains("| Part | Work | Status |"));
    assert!(!README.contains("Status: complete"));
}

// Given the README, when searched, then it has the cargo add install command and the version line.
#[test]
fn install_commands_present() {
    assert!(README.contains("cargo add ricemath-fluid-fittings"));
    assert!(README.contains("ricemath-fluid-fittings = \"0.1\""));
}

// Given the README, when searched, then no input table remains and no long signature is on one line.
#[test]
fn inputs_are_lists_and_long_signatures_are_split() {
    assert!(!README.contains("| Name | Type | Unit | Meaning | Limits |"));
    assert!(README.contains("- `cv` (`T`, unit US gallons per minute at 1 psi): US flow coefficient. Limits: more than 0."));
    assert!(!README
        .lines()
        .any(|l| l.trim().starts_with("pub fn ") && l.trim().len() > 72));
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
