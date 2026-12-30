//! Given/When/Then coverage for lint standard v1 and its gate integration.

mod support;
mod tool_present;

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

/// An `expect` attribute passed to the checker as data, not an attribute of this file.
fn expect_call(lints: &str, reason: Option<&str>) -> String {
    match reason {
        Some(reason) => format!("expect({lints}, reason = \"{reason}\")"),
        None => format!("expect({lints})"),
    }
}

#[test]
fn given_attribute_data_when_counted_then_only_real_lints_are_checked() {
    if support::skip_without_python() {
        return;
    }
    let attribute = expect_call("dead_code", Some("allow(dead_code) is forbidden"));
    let doc_word = "expect";
    let doc_lint = "unused_imports";
    let source = format!(
        r##"
#[doc = "allow(dead_code) and {doc_word}({doc_lint})"]
#[{attribute}]
fn probe() {{}}
// #[allow(dead_code)]
/* outer /* nested */ #[allow(dead_code)] */
const TEXT: &str = r#"#[allow(dead_code)]"#;
"##
    );
    assert_eq!(exceptions(&source), "1\n\n");
}

#[test]
fn given_suppressions_when_checked_then_reasons_and_each_lint_are_required() {
    if support::skip_without_python() {
        return;
    }
    assert!(exceptions("#[allow(dead_code)]").contains("allow attribute is forbidden"));
    assert!(
        exceptions("#[cfg_attr(test, allow(dead_code))]").contains("allow attribute is forbidden")
    );
    let missing_reason = format!("#[{}]", expect_call("dead_code", None));
    assert!(exceptions(&missing_reason).contains("expect attribute needs a reason string"));
    let inner = expect_call("dead_code, unused_imports", Some("bounded test"));
    let crate_attribute = format!("#![{inner}]");
    assert_eq!(exceptions(&crate_attribute), "2\n\n");
    let configured = format!(
        "#[cfg_attr(test, {})]",
        expect_call("dead_code", Some("test only"))
    );
    assert_eq!(exceptions(&configured), "1\n\n");
}

#[test]
fn given_suppression_markers_when_counted_then_baseline_must_match_per_file() {
    if support::skip_without_python() {
        return;
    }
    let body = expect_call("dead_code, unused_imports", Some("test"));
    let probe = format!("'#[{body}]'");
    let script = r"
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
    (root / 'src/probe.rs').write_text(PROBE_LITERAL)
    baseline = root / 'tools/lint/baseline.txt'
    baseline.write_text('src/probe.c 4\nsrc/probe.rs 2\n')
    assert check(root) == [], check(root)
    baseline.write_text('src/probe.c 3\nsrc/probe.rs 2\n')
    assert check(root) == [
        'check_lints: src/probe.c: exception count 4 differs from baseline 3']
"
    .replace("PROBE_LITERAL", &probe);
    let output = python(&script, "");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_repository_when_checked_then_configs_baselines_and_mutations_pass() {
    if support::skip_without_python() {
        return;
    }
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

#[test]
fn given_fixture_random_scope_when_sampled_then_sequences_and_caller_state_are_preserved() {
    if support::skip_without_python() {
        return;
    }
    let output = python(
        r"
import ast, contextlib, random
from pathlib import Path
source = ast.parse(Path('tools/oracle/gen_fixtures.py').read_text())
node = next(node for node in source.body
            if isinstance(node, ast.FunctionDef) and node.name == 'fixture_random')
namespace = {'random': random, 'contextmanager': contextlib.contextmanager}
exec(compile(ast.fix_missing_locations(ast.Module(body=[ast.ImportFrom(module='__future__',
    names=[ast.alias(name='annotations')], level=0), node], type_ignores=[])),
    '<fixture-random-test>', 'exec'), namespace)
scope = namespace['fixture_random']
original = random.getstate()
for seed in (20261201, 7):
    reference = random.Random(seed)
    with scope(seed) as rng:
        for _ in range(100):
            assert rng.randint(-1000, 1000) == reference.randint(-1000, 1000)
            assert rng.choice([-16, 16, -15, 13, 0]) == reference.choice([-16, 16, -15, 13, 0])
            actual, expected = list(range(16)), list(range(16))
            rng.shuffle(actual)
            reference.shuffle(expected)
            assert actual == expected
        outer = random.getstate()
        with scope(7):
            random.random()
        assert random.getstate() == outer
    assert random.getstate() == original
try:
    with scope(7):
        random.random()
        raise ValueError('probe')
except ValueError:
    pass
assert random.getstate() == original
",
        "",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_ruff_process_when_completed_then_diagnostics_and_failures_are_preserved() {
    if support::skip_without_python() {
        return;
    }
    let output = python(
        r"
import asyncio, json, runpy
from pathlib import Path
from unittest.mock import patch
run = runpy.run_path('tools/lint/check_lints.py')['run_ruff']
root = Path.cwd()
paths = ['tools/probe.py', '-option.py', 'space name.py']
class Process:
    returncode = 0
    stdout = b'[]'
    stderr = b''
    async def communicate(self):
        return self.stdout, self.stderr
process = Process()
async def spawn(*args, **kwargs):
    assert args == ('/resolved/ruff', 'check', '--config', 'tools/lint/ruff.toml',
                    '--output-format', 'json', '--', *paths)
    assert kwargs == {'cwd': root, 'stdout': asyncio.subprocess.PIPE,
                      'stderr': asyncio.subprocess.PIPE}
    return process
with patch('asyncio.create_subprocess_exec', spawn):
    assert asyncio.run(run(root, '/resolved/ruff', paths)) == set()
    process.returncode = 1
    process.stdout = json.dumps([{'filename': str(root / paths[0]), 'code': 'F401'},
                                {'filename': str(root / paths[0]), 'code': 'F401'}]).encode()
    assert asyncio.run(run(root, '/resolved/ruff', paths)) == {(paths[0], 'F401')}
    process.returncode = 2
    process.stderr = b'configuration error\n'
    try:
        asyncio.run(run(root, '/resolved/ruff', paths))
    except ValueError as error:
        assert str(error) == 'ruff failed: configuration error'
    else:
        raise AssertionError('Ruff failure was accepted')
",
        "",
    );
    assert!(output.status.success(), "{output:?}");
}

/// Given the report source, when lints are counted, then it needs no exceptions.
#[test]
fn given_validation_report_when_counted_then_no_lint_exceptions_remain() {
    if support::skip_without_python() {
        return;
    }
    assert_eq!(
        exceptions(include_str!("../examples/validation_report.rs")),
        "0\n\n"
    );
    assert!(
        !joined("tools/lint/baseline.txt")
            .lines()
            .any(|line| line.starts_with("examples/validation_report.rs "))
    );
}

/// Given this file, when exceptions are counted, then it needs no baseline entry.
#[test]
fn given_this_file_when_counted_then_no_expect_remains_for_dead_code_or_unused_imports() {
    if support::skip_without_python() {
        return;
    }
    assert_eq!(exceptions(include_str!("lint_standard.rs")), "0\n\n");
    assert!(
        !joined("tools/lint/baseline.txt")
            .lines()
            .any(|line| line.starts_with("tests/lint_standard.rs "))
    );
}

/// The text of a joined file, made at run time by `tools/parts.py`.
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run tools/parts.py");
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8 text")
}
