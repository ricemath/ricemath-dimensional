//! The manifests of the pyo3 package and of the root, and the no-unsafe rule of its source.

use std::fs;
use std::path::{Path, PathBuf};

/// The package folder `python/pyo3`.
fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The text of `path`.
fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The lines of the TOML table `name` of `text`, without blank lines and comments.
fn table(text: &str, name: &str) -> Vec<String> {
    let header = format!("[{name}]");
    let mut lines = text.lines().skip_while(|l| l.trim() != header);
    assert!(lines.next().is_some(), "no table {header}");
    lines
        .take_while(|l| !l.starts_with('['))
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

#[test]
fn root_workspace_excludes_the_package_only() {
    let root = read(&package().join("../../Cargo.toml"));
    let workspace = table(&root, "workspace");
    assert_eq!(
        workspace,
        [
            "members = [\"capi\", \"wasm\"]",
            "exclude = [\"python/pyo3\"]"
        ]
    );
    assert_eq!(
        root.matches("python/pyo3").count(),
        1,
        "the root names python/pyo3 once"
    );
}

#[test]
fn package_manifest() {
    let text = read(&package().join("Cargo.toml"));
    let lib = table(&text, "lib");
    assert!(
        lib.contains(&"crate-type = [\"cdylib\"]".to_string()),
        "{lib:?}"
    );
    assert!(
        lib.contains(&"name = \"_native_pyo3\"".to_string()),
        "{lib:?}"
    );
    let deps = table(&text, "dependencies");
    let pyo3: Vec<&String> = deps.iter().filter(|l| l.starts_with("pyo3 ")).collect();
    assert_eq!(pyo3.len(), 1, "{deps:?}");
    let pyo3 = pyo3.first().map_or("", |l| l.as_str());
    assert!(
        pyo3.contains("version = \"=0."),
        "pyo3 is pinned to one version: {pyo3}"
    );
    assert!(
        pyo3.contains("features = [\"abi3-py311\", \"extension-module\"]"),
        "{pyo3}"
    );
    assert!(
        deps.iter()
            .any(|l| l.starts_with("ricemath-dimensional = { path = \"../..\""))
    );
    assert!(!text.contains("numpy"), "no numpy dependency");
    let lock = read(&package().join("Cargo.lock"));
    assert!(
        lock.contains("name = \"pyo3\""),
        "the package has its own Cargo.lock"
    );
}

#[test]
fn lint_tables_equal_the_root() {
    let root = read(&package().join("../../Cargo.toml"));
    let own = read(&package().join("Cargo.toml"));
    for kind in ["rust", "clippy"] {
        let want = table(&root, &format!("workspace.lints.{kind}"));
        assert!(!want.is_empty());
        assert_eq!(table(&own, &format!("lints.{kind}")), want, "lints.{kind}");
    }
}

#[test]
fn no_unsafe() {
    let src = package().join("src");
    let root = read(&src.join("lib.rs"));
    assert!(root.lines().any(|l| l.trim() == "#![forbid(unsafe_code)]"));
    let mut seen = 0;
    for entry in fs::read_dir(&src).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        let text = read(&path);
        let words = [
            "unsafe {",
            "unsafe fn",
            "unsafe impl",
            "unsafe extern",
            "unsafe(",
        ];
        for word in words {
            assert!(!text.contains(word), "{} has `{word}`", path.display());
        }
        seen += 1;
    }
    assert!(seen >= 2, "lib.rs and errors.rs are scanned");
}
