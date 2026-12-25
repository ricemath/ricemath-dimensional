//! Java plain-call compatibility and page checks: the page order, the sentence that plain calls do
//! not change, the example that the gate compiles and runs, and the wiring of the Java tests.
#![cfg(test)]
use std::fs;
use std::process::Command;

mod tool_present;

fn read(path: &str) -> String {
    fs::read_to_string(path).expect(path)
}

#[test]
fn plain_example_comes_first_without_uncertainty_words() {
    // Given java/README.md, when the text before the uncertainty section is read, then it holds the plain call and no uncertainty word.
    let page = read("java/README.md");
    let at = page.find("## Uncertain inputs").unwrap();
    let head = page[..at].to_lowercase();
    assert!(head.contains("dimensional.reynolds(998.2, 1.5, 0.05, 0.001002)"));
    for word in ["uncertain", "measured", "stddev", "std_dev", "near_limit"] {
        assert!(
            !head.contains(word),
            "{word} before the uncertainty section"
        );
    }
}

#[test]
fn uncertainty_section_shows_both_calls_and_the_unchanged_sentence() {
    // Given java/README.md, when the uncertainty section is read, then plain and measured calls are side by side with the sentence.
    let page = read("java/README.md");
    let section = page.split("## Uncertain inputs").nth(1).unwrap();
    let section = section.split("\n## ").next().unwrap();
    assert!(section.contains("Plain calls do not change"));
    assert!(section.contains("Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002)"));
    assert!(section.contains("new Measured(1.5, 0.03)"));
    assert!(section.contains("near_limit"));
    let example = read("java/examples/UncertainExample.java");
    assert!(example.contains("Dimensional.reynolds(998.2, 1.5, 0.05, 0.001002)"));
    assert!(example.contains("new Measured(1.5, 0.03)"));
}

#[test]
fn gate_compiles_and_runs_the_java_checks_and_examples() {
    // Given tools/gate.sh, when the Java steps are read, then the compat test and both examples are built and run offline.
    let gate = read("tools/gate.sh");
    assert!(gate.matches("PlainCompatTest").count() >= 2);
    assert!(gate.contains("java/examples/UncertainExample.java"));
    assert!(gate.contains("UncertainExample > "));
    let test = read("java/src/test/java/com/ricemath/dimensional/PlainCompatTest.java");
    assert!(test.contains("Dimensional.reynolds(998.2f, 1.5f, 0.05f, 0.001002f)"));
    assert!(test.contains("must be finite and greater than 0"));
}

#[test]
fn page_checker_passes() {
    // Given the user pages, when tools/check_pages.py runs, then it exits 0.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
