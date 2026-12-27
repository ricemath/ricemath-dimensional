//! Given/When/Then coverage for the licence texts that compiled packages carry (NOTICE).

use std::fs;
use std::path::Path;
use std::process::Command;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

// Given NOTICE is the root notice file of the crate
// When its last section is read
// Then it holds the licence text of each crate in a compiled package
#[test]
fn notice_has_licence_text_of_compiled_crates() {
    let notice = read("NOTICE");
    assert!(notice.contains("==== Licence texts of the code that compiled packages contain ===="));
    assert!(notice.contains("---- libm 0.2.16 (MIT) ----"));
    assert!(notice.contains("---- pyo3 0.30.1 (MIT OR Apache-2.0) ----"));
    assert!(!notice.contains("libm (Rust crate), the only dependency, MIT OR Apache-2.0"));
}

// Given the notice tool is in the repository
// When it runs with --check
// Then NOTICE is current and the tool exits 0
#[test]
fn notice_tool_check_passes() {
    let root = env!("CARGO_MANIFEST_DIR");
    let status = Command::new("python3")
        .args(["-I", "tools/third_party_notices.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}

// Given the Go folder keeps a copy of NOTICE
// When it is compared with the root file
// Then the two are equal
#[test]
fn go_notice_equals_root_notice() {
    assert_eq!(read("NOTICE"), read("go/NOTICE"));
}

// Given the wheel is built from python/
// When its metadata is read
// Then NOTICE is one of its license files
#[test]
fn python_metadata_names_notice() {
    assert!(read("python/pyproject.toml").contains("\"NOTICE\""));
}

// Given the npm package and the C archive are built by their scripts
// When the scripts copy the licence files
// Then each copies NOTICE with LICENSE-MIT and LICENSE-APACHE
#[test]
fn npm_and_c_archive_copy_notice() {
    assert!(read("wasm/build-npm.sh").contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    assert!(read(".github/workflows/c-release.yml")
        .contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\""));
}
