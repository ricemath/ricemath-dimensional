//! User page acceptance checks.

use std::process::Command;

#[test]
fn page_checker_rejects_broken_pages() {
    // Given broken user pages, when checked, then each fault has a page-specific diagnostic.
    let status = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .status()
        .expect("run the page checker self-test");
    assert!(status.success());
}

#[test]
fn shared_pages_cover_the_api() {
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
        "## JavaScript 0.1.1 — 2026-12-12",
    ] {
        assert!(notes.contains(header), "missing {header}");
    }
    assert!(!notes.contains("not yet published"));
}
