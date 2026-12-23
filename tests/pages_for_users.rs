//! User page acceptance checks.

mod support;

use std::process::Command;

#[test]
fn page_checker_rejects_broken_pages() {
    if support::skip_without_python() {
        return;
    }
    // Given broken user pages, when checked, then each fault has a page-specific diagnostic.
    let status = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .status()
        .expect("run the page checker self-test");
    assert!(status.success());
}

#[test]
fn shared_pages_cover_the_api() {
    if support::skip_without_python() {
        return;
    }
    // Given the shared pages, when checked against Rust, then every public function is described.
    let status = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .status()
        .expect("run the page checker");
    assert!(status.success());
}

#[test]
fn release_notes_name_published_versions_and_dates() {
    // Given the releases, when notes are read, then each registry release has its date.
    let notes = include_str!("../CHANGELOG.md");
    for header in [
        "## Rust 0.1.0 — 2026-12-07",
        "## Rust 0.1.1 — 2026-12-08",
        "## Python 0.1.1 — 2026-12-11",
        "## Rust 0.1.2 and Python 0.1.2 — 2026-12-14",
        "## JavaScript 0.1.1 — 2026-12-12",
    ] {
        assert!(notes.contains(header), "missing {header}");
    }
    assert!(!notes.contains("not yet published"));
}

#[test]
fn introduction_gives_a_concrete_use_before_the_technical_terms() {
    // Given a new reader, when the introduction is read, then a pipe example explains the use.
    let page = std::fs::read_to_string("docs/pages/functions.md").unwrap();
    let intro = page
        .split("## In plain words\n")
        .nth(1)
        .unwrap()
        .split("**What you can do with it:**")
        .next()
        .unwrap();
    assert!(intro.contains("small test pipe"));
    assert!((1..=2).contains(&intro.matches('.').count()));
    assert!(!intro.contains("rational"));
    assert!(!intro.contains("dimensionless"));
    let audience = page
        .split("**Who uses it:**")
        .nth(1)
        .unwrap()
        .split("**Main topics:**")
        .next()
        .unwrap();
    assert!(
        (2..=5).contains(
            &audience
                .lines()
                .filter(|line| line.starts_with("- "))
                .count()
        )
    );
    assert!(audience.contains("engineer"));
    assert!(audience.contains("students"));
}

#[test]
fn missing_languages_have_anchors_status_and_no_dates() {
    // Given the missing languages, when their page is read, then each has a usable section.
    let page = std::fs::read_to_string("docs/pages/under-construction.md").unwrap();
    for (key, language) in [
        ("kotlin", "Kotlin"),
        ("fortran", "Fortran"),
        ("csharp", "C# and .NET"),
        ("php", "PHP"),
        ("swift", "Swift"),
        ("vb", "Visual Basic"),
    ] {
        let anchor = format!("<a id=\"{key}\"></a>");
        let section = page.split(&anchor).nth(1).expect("language anchor");
        let section = section.split("<a id=").next().unwrap();
        let section = section.split("\n---\n").next().unwrap();
        assert!(section.contains(&format!("## {language}\n")));
        assert!(section.contains("Under construction"));
        assert!(section.contains("[Rust page](../../README.md)"));
        assert!(!section.chars().any(|c| c.is_ascii_digit()));
    }
}

#[test]
fn gate_runs_the_page_check_and_its_self_test() {
    // Given the gate, when its steps are read, then both page checks run before its success line.
    let gate = include_str!("../tools/gate.sh");
    let check = gate.find("python3 -I tools/check_pages.py\n").unwrap();
    let self_test = gate
        .find("python3 -I tools/check_pages.py --self-test\n")
        .unwrap();
    let success = gate.rfind("GATE GREEN").unwrap();
    assert!(self_test < check && check < success);
}
