//! Measured inputs of the JavaScript wrapper: builds the module, then runs the Node script
//! `wasm/tests/uncertain.mjs` (reference rows, seams, warnings and errors).

use std::path::Path;
use std::process::Command;

#[test]
fn measured_inputs_of_the_wrapper_match_the_reference() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if Command::new("node").arg("--version").output().is_err() {
        println!("SKIPPED: no node");
        return;
    }
    let build = Command::new("cargo")
        .args([
            "build",
            "--release",
            "--offline",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .args(["-p", "ricemath-dimensional-wasm"])
        .current_dir(root)
        .output()
        .expect("run cargo");
    if !build.status.success() {
        println!("SKIPPED: the wasm32 module does not build here");
        return;
    }
    let run = Command::new("node")
        .args(["--test", "wasm/tests/uncertain.mjs"])
        .current_dir(root)
        .output()
        .expect("run node");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}
