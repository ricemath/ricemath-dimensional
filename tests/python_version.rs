//! The gate fails when the Python package version differs from the crate version.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Runs the version check of `tools/gate.sh` on a tree with the two given versions.
fn check(case: &str, crate_version: &str, python_version: &str) -> bool {
    let gate = include_str!("../tools/gate.sh");
    let script = gate
        .split_once("<<'PYTHON_VERSION'\n")
        .and_then(|(_, rest)| rest.split_once("\nPYTHON_VERSION\n"))
        .map(|(script, _)| script);
    assert!(script.is_some(), "tools/gate.sh has no version check");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    assert!(fs::create_dir_all(root.join("python")).is_ok());
    let manifest = format!("[package]\nversion = \"{crate_version}\"\n");
    assert!(fs::write(root.join("Cargo.toml"), manifest).is_ok());
    let project = format!("[project]\nversion = \"{python_version}\"\n");
    assert!(fs::write(root.join("python/pyproject.toml"), project).is_ok());
    let status = Command::new("python3")
        .args(["-I", "-c", script.unwrap_or_default()])
        .current_dir(&root)
        .status();
    status.is_ok_and(|status| status.success())
}

#[test]
fn given_equal_versions_when_the_gate_check_runs_then_it_passes() {
    assert!(check("version-equal", "9.8.7", "9.8.7"));
}

#[test]
fn given_a_different_python_version_when_the_gate_check_runs_then_it_fails() {
    assert!(!check("version-patch", "9.8.7", "9.8.6"));
    assert!(!check("version-prefix", "9.8.7", "9.8.70"));
}
