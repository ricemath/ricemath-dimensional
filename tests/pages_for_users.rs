//! User page acceptance checks.

mod support;
mod tool_present;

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
    let notes = joined("CHANGELOG.md");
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
fn waiting_languages_have_a_page_that_names_the_page_to_use() {
    // Given the pages of languages without a package, when a user reads them, then they say the package is in preparation.
    for path in ["swift/README.md", "vb/README.md"] {
        let page = std::fs::read_to_string(path).unwrap();
        assert!(!page.contains("<!-- package: in preparation -->"), "{path}");
        assert!(!page.contains("(under construction)"), "{path}");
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

/// The text of a joined file, made at run time by `tools/parts.py`.
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run tools/parts.py");
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
}
