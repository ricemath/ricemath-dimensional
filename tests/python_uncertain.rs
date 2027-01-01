//! Given the Python binding, uncertain inputs are optional and the stubs are generated.

use std::process::Command;

mod tool_present;

#[test]
fn stubs_equal_the_generator_output() {
    // Given the stub file, when the generator checks it, then each plain overload precedes its uncertain one.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_python_stubs.py", "--check"])
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn binding_depends_on_no_uncertainty_package() {
    // Given the binding sources, when they are read, then no uncertainty package is imported.
    for file in ["_functions.py", "_uncertain.py", "__init__.py"] {
        let text = std::fs::read_to_string(format!("python/pyrmathdimensional/{file}")).unwrap();
        let imports = text
            .lines()
            .filter(|l| l.starts_with("import ") || l.starts_with("from "));
        for line in imports {
            assert!(
                !line.contains("pyrmathuncertain") && !line.contains("uncertainties"),
                "{file}: {line}"
            );
        }
    }
}

#[path = "support/python_number_forms.rs"]
mod number_forms;
