//! Checks that README.md, the crates.io page of the crate, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Gives the byte position of a heading line that equals `heading` exactly.
fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn first_line_is_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-dimensional"));
}

#[test]
fn introduction_comes_before_the_first_section() {
    // Given the README, when the text after the title is read, then a description comes first.
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    assert!(!intro.starts_with('#'), "no introduction: {intro}");
    assert!(intro.contains("dimensional analysis"), "{intro}");
}

#[test]
fn main_headings_are_in_order() {
    // Given the README, when the headings are found, then Install, Example and Citations are in order.
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    let command = README
        .find("cargo add ricemath-dimensional")
        .expect("cargo add line");
    assert!(
        install < command && command < example,
        "cargo add must be under ## Install"
    );
}

#[test]
fn no_text_about_the_development_work() {
    // Given the README, when searched, then it has no text about the work on the repository.
    for text in [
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
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn other_languages_come_after_the_example() {
    // Given the README, when it has ## Other languages, then that section comes after ## Example.
    if let Some(languages) = heading_position("## Other languages") {
        let example = heading_position("## Example").expect("## Example");
        assert!(
            example < languages,
            "## Other languages must come after ## Example"
        );
    }
}

#[test]
fn each_language_has_a_header_a_status_and_a_link() {
    // Given ## Other languages, when read, then each language has a header, a status and its document.
    let start = heading_position("## Other languages").expect("## Other languages");
    let section = README.get(start..).unwrap_or_default();
    let end = section.find("\n## ").unwrap_or(section.len());
    let section = section.get(..end).unwrap_or_default();
    let mut previous = 0;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let marker = format!("\n{header}\n");
        let at = section
            .find(&marker)
            .unwrap_or_else(|| panic!("missing {header}"));
        assert!(previous <= at, "{header} is out of order");
        previous = at;
        let body = section.get(at + marker.len()..).unwrap_or_default();
        let body = body.split("\n### ").next().unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link to {document}"
        );
    }
}
