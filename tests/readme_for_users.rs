//! Checks that README.md, the crates.io page of the crate, is written for Rust users.

const README: &str = include_str!("../README.md");

#[test]
fn readme_fits_a_narrow_column() {
    // Given the README, when its lines are read, then no table has four or more columns
    // and no line of a Rust block is longer than 72 characters.
    let mut fence = None;
    for line in README.lines() {
        if let Some(info) = line.strip_prefix("```") {
            fence = match fence {
                Some(_) => None,
                None => Some(info),
            };
        } else if fence.is_some_and(|info| info.starts_with("rust")) {
            assert!(line.chars().count() <= 72, "long Rust line: {line}");
        } else if fence.is_none() && line.starts_with('|') {
            assert!(line.matches('|').count() < 5, "wide table row: {line}");
        }
    }
}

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
fn languages_line_and_description_come_before_install() {
    // Given the README, when its start is read, then the Languages line and a description come before Install.
    let languages = README.find("**Languages:**").expect("Languages line");
    let description = README.find("dimensional analysis").expect("description");
    let install = heading_position("## Install").expect("## Install");
    assert!(languages < description && description < install);
}

#[test]
fn main_headings_are_in_order() {
    // Given the README, when the headings are found, then they are in the page order.
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(previous <= at, "{heading} is out of order");
        previous = at;
    }
    let install = heading_position("## Install").expect("## Install");
    let quick = heading_position("## Quick start").expect("## Quick start");
    let command = README
        .find("cargo add ricemath-dimensional")
        .expect("cargo add line");
    assert!(install < command && command < quick);
    assert!(README.contains("<!-- user-page -->"));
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
fn old_sections_and_status_text_are_gone() {
    // Given the README, when searched, then the old language section and status text are absent.
    assert!(heading_position("## Other languages").is_none());
    assert!(!README.contains("not yet published"));
}
