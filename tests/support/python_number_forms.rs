//! The Python package has each number form of docs/number-forms.tsv, or its page says why not.

use std::{fs, path::PathBuf, process::Command};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn python(args: &[&str]) -> Option<std::process::Output> {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(root())
        .output()
        .ok()
}

#[test]
fn generated_python_forms_are_current() {
    // Given the list of forms, when the generator checks, then the files are current.
    let Some(output) = python(&["tools/gen_python_forms.py", "--check"]) else {
        return;
    };
    assert!(
        output.status.success(),
        "run: python3 -I tools/gen_python_forms.py"
    );
}

#[test]
fn assistant_groups_number_forms_under_the_plain_function() {
    // Given generated form aliases, when the assistant indexes them, then only their base needs an entry.
    let Some(output) = python(&[
        "-c",
        r#"import runpy
from types import ModuleType
checker = runpy.run_path('tools/check_assistant.py')
public = checker['public']
package = ModuleType('example')
for name in ('mach', 'mach_f32', 'mach_ratio', 'mach_i64', 'standalone_ratio'):
    exec(f'def {name}(): pass', vars(package))
assert set(public(package)) == {'mach', 'standalone_ratio'}
entry = {'function': 'mach', 'forms': ['mach_f32', 'mach_ratio', 'mach_i64']}
data = {'functions': [entry]}
assert checker['check_forms'](data, package) == []
for aliases in (['mach_f32'], ['mach_f32', 'mach_ratio', 'mach_i64', 'mach_exact']):
    entry['forms'] = aliases
    assert checker['check_forms'](data, package)
"#,
    ]) else {
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn assistant_examples_and_form_index_are_current() {
    // Given the new integer dispatch, when catalogue examples run, then their recorded results and aliases agree.
    let library = root().join("target/release/libricemath_dimensional_capi.so");
    if !library.exists() {
        eprintln!("SKIP: needs the release C library");
        return;
    }
    let output = Command::new("python3")
        .args(["tools/check_assistant.py", "pyrmathdimensional"])
        .current_dir(root())
        .env("PYTHONPATH", root().join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_DIMENSIONAL_LIB", library)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn each_form_of_the_list_is_in_the_table_or_on_the_page() {
    // Given a form in the list, when the coverage test runs, then Python has it or says why not.
    let list = fs::read_to_string(root().join("docs/number-forms.tsv")).unwrap();
    let table = fs::read_to_string(root().join("python/pyrmathdimensional/_forms.py")).unwrap();
    let page = fs::read_to_string(root().join("python/README.md")).unwrap();
    assert!(table.lines().next().unwrap().contains("@generated"));
    let mut checked = 0;
    for line in list.lines().skip(1) {
        let cell: Vec<&str> = line.split('\t').collect();
        if cell[2] != "yes" {
            continue;
        }
        checked += 1;
        let kept = !cell[8].contains('&');
        let entry = format!("    \"{}\": ", cell[1]);
        assert_eq!(table.contains(&entry), kept, "{}", cell[1]);
        if !kept || cell[5] == "-" || cell[6] == "-" {
            assert!(page.contains(cell[1]), "the page does not name {}", cell[1]);
        }
    }
    assert!(checked > 40);
}

#[test]
fn python_package_tests_of_the_forms_pass() {
    // Given the release C library, when pytest runs the form tests, then each form passes.
    let library = root().join("target/release/libricemath_dimensional_capi.so");
    let have = Command::new("python3")
        .args(["-c", "import pytest"])
        .status();
    if !library.exists() || !have.is_ok_and(|s| s.success()) {
        eprintln!("SKIP: needs the release C library and pytest");
        return;
    }
    let output = Command::new("python3")
        .args([
            "-m",
            "pytest",
            "-q",
            "-p",
            "no:cacheprovider",
            "python/tests/test_number_forms.py",
        ])
        .current_dir(root())
        .env("PYTHONPATH", root().join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_DIMENSIONAL_LIB", &library)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
