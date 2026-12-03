//! Given/When/Then coverage for lint standard v1 and its gate integration.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn python(runner: &str, source: &str) -> Output {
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

fn exceptions(source: &str) -> String {
    let output = python(
        r"
import runpy, sys
check = runpy.run_path('tools/lint/check_lints.py')['rust_exceptions']
faults = []
print(check(sys.stdin.read(), 'src/probe.rs', faults))
print('\n'.join(faults))
",
        source,
    );
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn given_attribute_data_when_counted_then_only_real_lints_are_checked() {
    let source = r##"
#[doc = "allow(dead_code) and expect(unused_imports)"]
#[expect(dead_code, reason = "allow(dead_code) is forbidden")]
fn probe() {}
// #[allow(dead_code)]
/* outer /* nested */ #[allow(dead_code)] */
const TEXT: &str = r#"#[allow(dead_code)]"#;
"##;
    assert_eq!(exceptions(source), "1\n\n");
}

#[test]
fn given_suppressions_when_checked_then_reasons_and_each_lint_are_required() {
    assert!(exceptions("#[allow(dead_code)]").contains("allow attribute is forbidden"));
    assert!(
        exceptions("#[cfg_attr(test, allow(dead_code))]").contains("allow attribute is forbidden")
    );
    assert!(exceptions("#[expect(dead_code)]").contains("expect attribute needs a reason string"));
    assert_eq!(
        exceptions("#![expect(dead_code, unused_imports, reason = \"bounded test\")]"),
        "2\n\n"
    );
    assert_eq!(
        exceptions("#[cfg_attr(test, expect(dead_code, reason = \"test only\"))]"),
        "1\n\n"
    );
}

#[test]
fn given_suppression_markers_when_counted_then_baseline_must_match_per_file() {
    let output = python(
        r"
import runpy, tempfile
from pathlib import Path
check = runpy.run_path('tools/lint/check_lints.py')['check_counts']
with tempfile.TemporaryDirectory(prefix='dimensional-lint-counts-') as directory:
    root = Path(directory)
    (root / 'src').mkdir()
    (root / 'tools/lint').mkdir(parents=True)
    markers = ('// NO' + 'LINT\n// NO' + 'LINTNEXTLINE\n// cppcheck-' +
               'suppress unused\n//no' + 'lint:example\n')
    (root / 'src/probe.c').write_text(markers)
    (root / 'src/probe.rs').write_text(
        '#[expect(dead_code, unused_imports, reason = " + '"test"' + r") ]')
    baseline = root / 'tools/lint/baseline.txt'
    baseline.write_text('src/probe.c 4\nsrc/probe.rs 2\n')
    assert check(root) == [], check(root)
    baseline.write_text('src/probe.c 3\nsrc/probe.rs 2\n')
    assert check(root) == [
        'check_lints: src/probe.c: exception count 4 differs from baseline 3']
",
        "",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_repository_when_checked_then_configs_baselines_and_mutations_pass() {
    for args in [
        vec!["-I", "tools/lint/check_lints.py"],
        vec!["-I", "tools/lint/check_lints.py", "--self-test"],
    ] {
        let output = Command::new("python3")
            .args(args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with("lint standard v1: ok, ")
        );
    }
    let gate = include_str!("../tools/gate.sh");
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")));
    }
    assert!(gate.contains("python3 -I tools/lint/check_lints.py --self-test"));
}
