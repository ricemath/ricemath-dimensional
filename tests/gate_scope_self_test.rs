//! Runs the self-test of `tools/gate_scope.py` (the review gate that leaves out steps of unchanged languages).

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            eprintln!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .current_dir(root)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .output()
        .expect("run python3 tools/gate_scope.py --self-test");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output: {text}"
    );
}

#[test]
fn given_no_review_base_when_scope_is_requested_then_the_whole_gate_is_required() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        return;
    }
    for base in [None, Some("invalid-base")] {
        let mut command = Command::new("python3");
        command
            .current_dir(root)
            .args(["-I", "tools/gate_scope.py", "target/unused-scoped-gate.sh"])
            .env_remove("SKYBUILD_REVIEW_BASE");
        if let Some(value) = base {
            command.env("SKYBUILD_REVIEW_BASE", value);
        }
        let out = command.output().expect("run the review scope selector");
        assert_eq!(out.status.code(), Some(3));
        assert!(out.stdout.is_empty());
    }
}
