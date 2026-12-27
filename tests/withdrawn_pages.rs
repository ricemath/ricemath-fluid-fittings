//! Given docs/withdrawn.txt, when a language page describes a name of the file, then the section or
//! the table row of that name carries the word `Withdrawn`, and no example prints a number for it.

use std::fs;
use std::path::PathBuf;

const PAGES: &[&str] = &[
    "README.md",
    "docs/c-api.md",
    "docs/matlab.md",
    "docs/pages/functions.md",
    "docs/python.md",
    "docs/go.md",
    "docs/wasm.md",
    "docs/excel.md",
    "docs/excel-xll.md",
    "docs/perl.md",
    "cobol/README.md",
    "csharp/README.md",
    "fortran/README.md",
    "go/README.md",
    "java/README.md",
    "perl/README.md",
    "python/README.md",
    "r/README.md",
    "wasm/js/README.md",
];

const METERS: &[&str] = &["Isa1932Nozzle", "LongRadiusNozzle", "VenturiNozzle"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The base names of docs/withdrawn.txt (no suffix form, no meter part), and the meter names.
fn withdrawn_names() -> Vec<String> {
    let text = fs::read_to_string(root().join("docs/withdrawn.txt")).expect("docs/withdrawn.txt");
    let mut names: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .filter(|n| !n.contains('['))
        .filter(|n| !n.ends_with("_u") && !n.ends_with("_propagate"))
        .map(str::to_owned)
        .collect();
    let mut spelled = Vec::new();
    for name in &names {
        let camel: String = name
            .split('_')
            .map(|p| {
                let mut c = p.chars();
                c.next()
                    .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                    .unwrap_or_default()
            })
            .collect();
        let lower = camel[..1].to_ascii_lowercase() + &camel[1..];
        spelled.extend([camel, lower, name.to_ascii_uppercase()]);
    }
    names.extend(spelled);
    names.extend(METERS.iter().map(|m| (*m).to_owned()));
    names
}

/// True when `name` occurs in `text` as a whole word of letters, digits and underscore.
fn has_word(text: &str, name: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + name.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

/// A unit of a page: a table row, or the other lines of one section (with its heading).
struct Unit {
    place: String,
    heading: String,
    text: String,
}

fn units(page: &str, text: &str) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut heading = String::new();
    let mut body = String::new();
    let mut start = 0;
    let mut fenced = false;
    let flush = |heading: &str, body: &mut String, start: usize, out: &mut Vec<Unit>| {
        out.push(Unit {
            place: format!("{page}:{start}"),
            heading: heading.to_owned(),
            text: core::mem::take(body),
        });
    };
    for (i, line) in text.lines().enumerate() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && line.starts_with('#') && !line.starts_with("#!") {
            flush(&heading, &mut body, start, &mut out);
            heading = line.to_owned();
            start = i + 1;
            body.push_str(line);
            body.push('\n');
        } else if !fenced && line.starts_with('|') {
            out.push(Unit {
                place: format!("{page}:{}", i + 1),
                heading: String::new(),
                text: line.to_owned(),
            });
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    flush(&heading, &mut body, start, &mut out);
    out
}

fn read(page: &str) -> String {
    fs::read_to_string(root().join(page)).unwrap_or_else(|e| panic!("{page}: {e}"))
}

// Given a page, when a section or a row names a withdrawn name, then it has the word Withdrawn.
#[test]
fn each_section_or_row_with_a_withdrawn_name_says_withdrawn() {
    let names = withdrawn_names();
    let mut faults = Vec::new();
    for page in PAGES {
        for unit in units(page, &read(page)) {
            let hit = names.iter().find(|n| has_word(&unit.text, n));
            if let Some(name) = hit {
                if !unit.text.contains("Withdrawn") {
                    faults.push(format!(
                        "{}: names {name} without the word Withdrawn",
                        unit.place
                    ));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// Given a page, when it has a section of mass_flow or differential_pressure, then the section says
// that the three nozzle and venturi meters give no value.
#[test]
fn meter_sections_name_the_three_meters_without_value() {
    let mut faults = Vec::new();
    for page in PAGES {
        for unit in units(page, &read(page)) {
            let flat: String = unit
                .heading
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .collect::<String>()
                .to_ascii_lowercase();
            let is_meter = flat.ends_with("massflow") || flat.ends_with("differentialpressure");
            if is_meter && !unit.text.contains("Withdrawn") {
                faults.push(format!(
                    "{}: meter section without the word Withdrawn",
                    unit.place
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

// Given a page, when a section of a withdrawn function has an example, then it shows no number.
#[test]
fn no_example_of_a_withdrawn_function_prints_a_number() {
    let names = withdrawn_names();
    let mut faults = Vec::new();
    for page in PAGES {
        for unit in units(page, &read(page)) {
            let in_head = names
                .iter()
                .filter(|n| !METERS.contains(&n.as_str()))
                .any(|n| has_word(&unit.heading, n));
            if !in_head {
                continue;
            }
            for line in unit.text.lines() {
                let printed = ["out=", "Printed result", "result="]
                    .iter()
                    .any(|m| line.contains(m))
                    || line.trim().parse::<f64>().is_ok();
                if printed && !line.contains("NoValue") && !line.contains("no_value") {
                    faults.push(format!("{}: prints a number: {line}", unit.place));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
