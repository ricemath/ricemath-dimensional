//! Given/When/Then coverage for the public-function rustdoc gate check.

mod support;
mod tool_present;

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: &str) -> Output {
    let runner = r#"
import runpy, sys
check = runpy.run_path('tools/lint/check_fn_docs.py')['check_source']
errors = check(sys.stdin.read())
for line, name, missing in errors:
    print(f'src/sample.rs:{line}: {name}: missing {", ".join(missing)}')
sys.exit(bool(errors))
"#;
    let mut child = Command::new("python3")
        .args(["-I", "-c", runner])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Use the function.\n/// # Examples\n/// An example.\n/// # See also\n/// Related functions.\n";

#[test]
fn given_missing_sections_when_checked_then_names_and_lines_are_reported() {
    if support::skip_without_python() {
        return;
    }
    let output = check("pub fn bare() {}\nimpl Item {\n    pub const fn value() -> u8 { 0 }\n}");
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("src/sample.rs:1: bare: missing # Usage, # Examples, # See also"));
    assert!(text.contains("src/sample.rs:3: value: missing # Usage, # Examples, # See also"));
    for section in ["# Usage", "# Examples", "# See also"] {
        let source = DOCS.replace(section, "# Other") + "pub fn sample() {}";
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8(output.stdout).unwrap().contains(section));
    }
}

#[test]
fn given_result_return_when_checked_then_errors_section_is_required() {
    if support::skip_without_python() {
        return;
    }
    let signature = "pub fn sample<T: Into<Result<(), E>>>(\n x: T,\n)\n -> core::result::Result<T, E>\nwhere T: Copy { loop {} }";
    let output = check(&(DOCS.to_owned() + signature));
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("missing # Errors")
    );
    let output = check(&(DOCS.to_owned() + "/// # Errors\n/// Invalid input.\n" + signature));
    assert!(output.status.success(), "{output:?}");
    let output = check(
        &(DOCS.to_owned() + "pub fn callback<F: Fn() -> ()>(f: F) -> Result<(), E> { loop {} }"),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("missing # Errors")
    );
}

#[test]
fn given_valid_docs_when_checked_then_attributes_and_non_result_returns_pass() {
    if support::skip_without_python() {
        return;
    }
    let source = DOCS.to_owned()
        + "#[must_use]\n#[cfg_attr(\n feature = \"std\", deprecated(note = \"example\")\n)]\npub const fn sample() -> u8 { 0 }\n"
        + DOCS
        + "pub fn consume(x: Result<(), E>) {}\n"
        + DOCS
        + "pub fn generic<T: Into<Result<(), E>>>() -> T { loop {} }";
    let output = check(&source);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_non_items_and_unattached_docs_when_checked_then_only_public_items_count() {
    if support::skip_without_python() {
        return;
    }
    let source = "// pub fn comment() {}\n/* pub fn block() {} */\nconst TEXT: &str = r#\"pub fn string() {}\"#;\nfn private() {}\npub(crate) fn internal() {}\n";
    assert!(check(source).status.success());
    assert!(
        check("/* outer /* nested */ pub fn still_comment() {} */")
            .status
            .success()
    );
    let output = check(&(DOCS.to_owned() + "struct Other;\npub fn bare() {}"));
    assert_eq!(output.status.code(), Some(1));
    let output =
        check("/// ```\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn bare() {}");
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn given_crate_when_checker_runs_then_all_public_functions_pass() {
    if support::skip_without_python() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
}
