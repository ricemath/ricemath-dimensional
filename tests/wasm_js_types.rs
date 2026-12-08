//! Type check of the JavaScript wrapper of the WebAssembly module with the lint standard options.
//!
//! The lint configuration includes `wasm/js/*.js` and `wasm/js/*.d.ts`; the compiler then takes the
//! declaration file and leaves out the script of the same name. This test names the script.

use std::path::Path;
use std::process::Command;

#[test]
fn wrapper_script_has_no_type_finding() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("wasm/js/dimensional.js");
    let lint = root.join("tools/lint/tsconfig.lint.json");
    if !script.is_file() || Command::new("tsc").arg("--version").output().is_err() {
        println!("SKIPPED: no wrapper script or no tsc");
        return;
    }
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wasm-js-types.tsconfig.json");
    let text = format!(
        r#"{{"extends":"{}","files":["{}"],"include":[]}}"#,
        lint.display(),
        script.display()
    );
    std::fs::write(&project, text).expect("write the project file");
    let output = Command::new("tsc")
        .arg("-p")
        .arg(&project)
        .output()
        .expect("run tsc");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
