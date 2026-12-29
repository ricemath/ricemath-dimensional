//! Acceptance checks for the executable first-steps notebook.

mod tool_present;

use std::{path::PathBuf, process::Command};

fn python(tool: &str) -> Command {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut command = Command::new("python3");
    command
        .arg(root.join("tools").join(tool))
        .current_dir(&root)
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env(
            "RICEMATH_DIMENSIONAL_LIB",
            root.join("target/release/libricemath_dimensional_capi.so"),
        );
    command
}

fn available() -> bool {
    if !tool_present::tool_present("python3", "--version") {
        return false;
    }
    let exists = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/release/libricemath_dimensional_capi.so")
        .exists();
    if !exists {
        eprintln!("SKIP: notebook replay needs the gate's release C library");
    }
    exists
}

#[test]
fn generator_runs_twice_with_identical_bytes() {
    // Given the Markdown, when generated twice, then both notebooks match the stored bytes.
    if !available() {
        return;
    }
    let directory = PathBuf::from("target").join(format!("notebook-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let output = directory.join("first_steps.ipynb");
    let mut first = None;
    for _ in 0..2 {
        let status = python("gen_notebook.py")
            .arg("--output")
            .arg(&output)
            .status()
            .unwrap();
        assert!(status.success());
        let bytes = std::fs::read(&output).unwrap();
        if let Some(previous) = first {
            assert_eq!(bytes, previous);
        }
        assert_eq!(bytes, std::fs::read("notebooks/first_steps.ipynb").unwrap());
        first = Some(bytes);
    }
}

#[test]
fn stored_outputs_match_the_gate_package() {
    // Given the notebook, when replayed, then all stored outputs and guide results agree.
    if !available() {
        return;
    }
    let output = python("check_notebook.py").output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("6 guide results"));
}

#[test]
fn changed_number_fails_and_names_its_cell() {
    // Given a changed stored number, when replayed, then the checker names the failing cell.
    if !available() {
        return;
    }
    let original = std::fs::read_to_string("notebooks/first_steps.ipynb").unwrap();
    let changed = original.replacen("12.0\\n", "13.0\\n", 1);
    assert_ne!(original, changed);
    let path = PathBuf::from("target").join(format!("notebook-bad-{}.ipynb", std::process::id()));
    std::fs::write(&path, changed).unwrap();
    let output = python("check_notebook.py")
        .arg("--notebook")
        .arg(path)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("cell 6"));
}

#[test]
fn runner_handles_expressions_tolerance_and_optional_plotting() {
    // Given edge cases, when the runner self-checks, then output capture and comparisons hold.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    assert!(
        python("check_notebook.py")
            .arg("--self-test")
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn gate_runs_notebook_checks_before_success() {
    // Given the gate, when read, then both notebook commands precede its final success line.
    let gate = include_str!("../tools/gate.sh");
    let generate = gate.find("python3 tools/gen_notebook.py --check").unwrap();
    let check = gate.find("python3 tools/check_notebook.py").unwrap();
    assert!(generate < check && check < gate.rfind("GATE GREEN").unwrap());
}
