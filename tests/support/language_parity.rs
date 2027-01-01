//! Tests of the gap folder of `tools/check_language_functions.py`, in a temporary tree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

/// Make a tree with the tool, a header of three functions and the language folders.
fn tree(name: &str, have: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rm_gaps_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("capi/include")).unwrap();
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    let header = "int rm_dimen_alpha(int);\nint rm_dimen_beta(int);\nint rm_dimen_gamma(int);\n";
    fs::write(root.join("capi/include/ricemath_dimen.h"), header).unwrap();
    for (language, text) in have {
        fs::create_dir_all(root.join(language)).unwrap();
        fs::write(root.join(language).join("lib.go"), text).unwrap();
    }
    root
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn gap(root: &Path, language: &str, names: &[&str]) {
    let dir = root.join("tools/language_gaps");
    fs::create_dir_all(&dir).unwrap();
    let body = names.join("\n") + "\n";
    fs::write(dir.join(format!("{language}.txt")), format!("{HEAD}{body}")).unwrap();
}

fn read(root: &Path, language: &str) -> Option<String> {
    fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt"))).ok()
}

fn err(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn two_languages_with_one_function_make_two_files() {
    // go has only alpha; java has only alpha too (the tree has go and java folders).
    let root = tree("two", &[("go", "alpha"), ("java", "alpha")]);
    let java = root.join("java/lib.java");
    fs::rename(root.join("java/lib.go"), java).unwrap();
    gap(&root, "go", &["beta", "gamma"]);
    gap(&root, "java", &["beta", "gamma"]);
    let out = run(&root, &[]);
    assert!(out.status.success(), "{}", err(&out));
    assert!(read(&root, "go").is_some() && read(&root, "java").is_some());
}

#[test]
fn write_takes_a_present_function_out_of_one_file_only() {
    let root = tree("write", &[("go", "alpha beta"), ("java", "alpha")]);
    fs::rename(root.join("java/lib.go"), root.join("java/lib.java")).unwrap();
    gap(&root, "go", &["beta", "gamma"]);
    gap(&root, "java", &["beta", "gamma"]);
    let java_before = read(&root, "java").unwrap();
    let out = run(&root, &[]);
    assert!(
        err(&out).contains("go: beta is there: run --write"),
        "{}",
        err(&out)
    );
    let out = run(&root, &["--write"]);
    assert!(out.status.success(), "{}", err(&out));
    assert_eq!(read(&root, "go").unwrap(), format!("{HEAD}gamma\n"));
    assert_eq!(read(&root, "java").unwrap(), java_before);
}

#[test]
fn write_removes_an_empty_file_and_adds_no_line() {
    let root = tree("empty", &[("go", "alpha beta gamma")]);
    gap(&root, "go", &["gamma"]);
    assert!(run(&root, &["--write"]).status.success());
    assert!(read(&root, "go").is_none());
    // a function that is absent and not in the list is not added
    let root = tree("noadd", &[("go", "alpha")]);
    gap(&root, "go", &["beta"]);
    let out = run(&root, &["--write"]);
    assert!(err(&out).contains("go: gamma is absent"), "{}", err(&out));
    assert_eq!(read(&root, "go").unwrap(), format!("{HEAD}beta\n"));
}

#[test]
fn write_makes_the_folder() {
    let root = tree("mkdir", &[("go", "alpha beta gamma")]);
    assert!(run(&root, &["--write"]).status.success());
    assert!(root.join("tools/language_gaps").is_dir());
}

#[test]
fn a_wrong_file_name_and_the_old_file_are_errors() {
    let root = tree("bad", &[("go", "alpha beta gamma")]);
    gap(&root, "klingon", &["beta"]);
    let out = run(&root, &[]);
    assert!(
        !out.status.success() && err(&out).contains("klingon.txt"),
        "{}",
        err(&out)
    );
    let root = tree("old", &[("go", "alpha beta gamma")]);
    fs::write(root.join("tools/language_gaps.txt"), "beta: go\n").unwrap();
    let out = run(&root, &[]);
    assert!(!out.status.success());
    assert!(
        err(&out).contains("git rm") && err(&out).contains("--write"),
        "{}",
        err(&out)
    );
}

fn git(root: &Path, args: &[&str]) -> Option<Output> {
    Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(root)
        .output()
        .ok()
}

#[test]
fn two_branches_in_two_languages_merge_without_a_conflict() {
    if git(Path::new("."), &["--version"]).is_none() {
        return; // no git, as in the unpacked crate
    }
    let root = tree("merge", &[("go", "alpha beta"), ("java", "alpha")]);
    fs::rename(root.join("java/lib.go"), root.join("java/lib.java")).unwrap();
    gap(&root, "go", &["beta", "gamma"]);
    gap(&root, "java", &["beta", "gamma"]);
    git(&root, &["init", "-q", "-b", "base"]).unwrap();
    git(&root, &["add", "-A"]).unwrap();
    assert!(
        git(&root, &["commit", "-qm", "base"])
            .unwrap()
            .status
            .success()
    );
    git(&root, &["checkout", "-qb", "one"]).unwrap();
    assert!(run(&root, &["--write"]).status.success());
    git(&root, &["commit", "-qam", "one"]).unwrap();
    git(&root, &["checkout", "-q", "base"]).unwrap();
    git(&root, &["checkout", "-qb", "two"]).unwrap();
    fs::write(root.join("java/lib.java"), "alpha beta").unwrap();
    assert!(run(&root, &["--write"]).status.success());
    git(&root, &["commit", "-qam", "two"]).unwrap();
    let merged = git(&root, &["merge", "-q", "--no-edit", "one"]).unwrap();
    assert!(
        merged.status.success(),
        "{}",
        String::from_utf8_lossy(&merged.stdout)
    );
    assert_eq!(read(&root, "go").unwrap(), format!("{HEAD}gamma\n"));
    assert_eq!(read(&root, "java").unwrap(), format!("{HEAD}gamma\n"));
}

// Given repository-only gap tests, when Cargo lists the crate, then neither their harness nor
// their support module is shipped without the Python tool that they require.
#[test]
fn repository_gap_tests_are_left_out_of_the_crate() {
    let out = Command::new(env!("CARGO"))
        .args(["package", "--list", "--allow-dirty", "--offline"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo package --list");
    assert!(out.status.success(), "{}", err(&out));
    let files = String::from_utf8(out.stdout).unwrap();
    for path in [
        "tests/language_parity.rs",
        "tests/language_pages.rs",
        "tests/support/language_parity.rs",
        "tools/check_language_functions.py",
    ] {
        assert!(!files.lines().any(|line| line == path), "packaged {path}");
    }
}

// Given a merge conflict in a gap list, when a contributor reads the rules, then the rules
// name the base version, the deletion command and the command to rebuild proven gaps.
#[test]
fn gap_conflict_rules_name_the_rebuild_command() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    let section = rules
        .split("### The list of functions that a language does not have yet")
        .nth(1)
        .unwrap()
        .split("## Number forms")
        .next()
        .unwrap();
    for text in [
        "tools/language_gaps/LANGUAGE.txt",
        "python3 -I tools/check_language_functions.py --write",
        "After a merge conflict",
        "version of the base",
        "git rm",
        "Never join both sides",
    ] {
        assert!(section.contains(text), "missing conflict rule: {text}");
    }
}
