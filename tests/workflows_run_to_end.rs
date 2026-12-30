//! Reads the release workflows and checks that each job installs what it calls.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

const SETUP_JAVA: &str = "actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961";

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github/workflows")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut out = Vec::new();
    if !dir.is_dir() {
        println!("no .github/workflows folder here (unpacked crate): skipped");
        return out;
    }
    for entry in fs::read_dir(dir).expect("workflow folder") {
        let name = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        {
            let text = read(&name);
            out.push((name, text));
        }
    }
    out
}

/// Split a workflow text into (job name, job text) pairs.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// Undefined `$LIB_` names of a workflow text.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut defined = BTreeSet::new();
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("LIB_") {
            if let Some(end) = rest.find(':') {
                defined.insert(format!("LIB_{}", &rest[..end]));
            }
        }
        // names set with `echo "LIB_X=..." >> "$GITHUB_ENV"`
        if let Some(pos) = t.find("\"LIB_") {
            if let Some(eq) = t[pos..].find('=') {
                defined.insert(t[pos + 1..pos + eq].to_string());
            }
        }
    }
    let mut missing = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(off) = text[i..].find("LIB_") {
        let start = i + off;
        let mut end = start;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end] == b'_'
                || bytes[end].is_ascii_digit())
        {
            end += 1;
        }
        let name = &text[start..end];
        let before = if start > 0 { bytes[start - 1] } else { b' ' };
        let used =
            before == b'$' || before == b'{' || (before == b'.' && text[..start].ends_with("env."));
        if used && !defined.contains(name) {
            missing.insert(name.to_string());
        }
        i = end.max(start + 4);
    }
    missing.into_iter().collect()
}

#[test]
fn every_lib_name_is_defined() {
    for (file, text) in workflows() {
        let missing = undefined_lib_names(&text);
        assert!(missing.is_empty(), "{file}: undefined names {missing:?}");
    }
}

#[test]
fn undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

fn first_line_with(job: &str, needle: &str) -> Option<usize> {
    job.lines()
        .position(|l| l.contains(needle) && !l.trim_start().starts_with('#'))
}

#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    for (file, text) in workflows() {
        for (name, job) in jobs(&text) {
            if let Some(use_at) = first_line_with(&job, "cpanm --notest") {
                let install = first_line_with(&job, "apt-get install -y cpanminus");
                assert!(
                    install.is_some_and(|i| i < use_at),
                    "{file}:{name}: cpanm not installed first"
                );
                let env =
                    first_line_with(&job, "PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
                assert!(
                    env.is_some_and(|i| i < use_at),
                    "{file}:{name}: no PERL5LIB in GITHUB_ENV"
                );
                let path = first_line_with(&job, "$HOME/perl5/bin\" >> \"$GITHUB_PATH\"");
                assert!(path.is_some(), "{file}:{name}: no perl5/bin in GITHUB_PATH");
            }
            if let Some(use_at) = first_line_with(&job, "-m pytest") {
                let install = job
                    .lines()
                    .position(|l| l.contains("pip install") && l.contains("pytest"));
                assert!(
                    install.is_some_and(|i| i < use_at),
                    "{file}:{name}: pytest not installed first"
                );
            }
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    for (file, text) in workflows() {
        assert!(
            !text.contains("JAVA_HOME_"),
            "{file}: search over JAVA_HOME names"
        );
        for (name, job) in jobs(&text) {
            let uses_java = job.lines().any(|l| {
                let t = l.trim_start();
                !t.starts_with('#')
                    && (t.starts_with("javac ")
                        || t.starts_with("java ")
                        || t.contains("mvn -B")
                        || t.contains("$(find java") && t.contains("javac"))
            });
            if uses_java {
                let setup = first_line_with(&job, SETUP_JAVA)
                    .unwrap_or_else(|| panic!("{file}:{name}: no setup-java"));
                let first = job
                    .lines()
                    .position(|l| {
                        l.contains("javac ") || l.contains("java --") || l.contains("mvn -B")
                    })
                    .expect("use");
                assert!(setup < first, "{file}:{name}: setup-java after first use");
                assert!(
                    job.contains("distribution: temurin") && job.contains("java-version: '25'")
                );
            }
        }
    }
}

/// The `run:` text of the step that compares the tag with the tarball.
fn release_check_script() -> String {
    let text = read("cpan.yml");
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains("- name: Check version and skip existing release"))
        .expect("step");
    let run = (at..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run");
    let indent = lines[run + 1].len() - lines[run + 1].trim_start().len();
    let mut script = String::new();
    for l in &lines[run + 1..] {
        if !l.trim().is_empty() && l.len() - l.trim_start().len() < indent {
            break;
        }
        script.push_str(l.get(indent..).unwrap_or(""));
        script.push('\n');
    }
    script
}

fn run_check(tag: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!("wf-run-{}-{}", std::process::id(), tag));
    let bin = tmp.join("bin");
    fs::create_dir_all(&bin).expect("dirs");
    fs::write(tmp.join("Math-RiceMath-Dimensional-v0.2.0.tar.gz"), "").expect("tarball");
    let curl = bin.join("curl");
    fs::write(&curl, "#!/bin/sh\nprintf 404\n").expect("curl");
    let status = Command::new("chmod")
        .arg("+x")
        .arg(&curl)
        .status()
        .expect("chmod");
    assert!(status.success());
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::new("bash")
        .args(["-e", "-c", &release_check_script()])
        .current_dir(&tmp)
        .env("PATH", path)
        .env("GITHUB_REF_NAME", tag)
        .env("GITHUB_OUTPUT", tmp.join("out"))
        .output()
        .expect("bash");
    out.status.success()
}

#[test]
fn tag_check_passes_for_matching_tags_and_fails_for_other() {
    if !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".github/workflows")
        .is_dir()
    {
        println!("no .github/workflows folder here (unpacked crate): skipped");
        return;
    }
    assert!(run_check("v0.2.0"));
    assert!(run_check("perl-v0.2.0"));
    assert!(!run_check("v0.2.1"));
}
