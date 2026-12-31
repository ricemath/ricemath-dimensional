//! Given/When/Then coverage for tools/lint.sh, run in a temporary git repository with a false linter.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const UTILITIES: [&str; 12] = [
    "git", "sh", "dirname", "mktemp", "rm", "cut", "sort", "grep", "printf", "cat", "touch", "tee",
];

/// The script of the repository, or None in a copy that has no tools/ folder (the unpacked crate file).
fn script_text() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("no tools/ folder here: lint script test skipped");
        return None;
    }
    Some(fs::read_to_string(root.join("tools/lint.sh")).expect("tools/lint.sh is absent"))
}

fn find_utility(name: &str) -> PathBuf {
    ["/usr/bin", "/bin"]
        .iter()
        .map(|dir| Path::new(dir).join(name))
        .find(|path| path.exists())
        .unwrap_or_else(|| panic!("utility {name} not found"))
}

fn run(dir: &Path, program: &str, args: &[&str], path: &Path) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.org")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.org")
        .output()
        .unwrap()
}

/// A temporary repository with the script, two language folders and a small PATH of its own.
struct Probe {
    dir: PathBuf,
    path: PathBuf,
}

impl Probe {
    fn new(tag: &str, script: &str, with_compiler: bool) -> Probe {
        let dir = std::env::temp_dir().join(format!("lint_script_{}_{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).unwrap();
        for name in UTILITIES {
            std::os::unix::fs::symlink(find_utility(name), bin.join(name)).unwrap();
        }
        let fake = "#!/bin/sh\nfor a in \"$@\"; do [ -f \"$a\" ] && grep -q FINDING \"$a\" && exit 1; done\nexit 0\n";
        let mut tools = vec!["perlcritic", "podchecker"];
        if with_compiler {
            tools.extend(["cc", "c++"]);
        }
        for name in tools {
            fs::write(bin.join(name), fake).unwrap();
            run(
                &dir,
                "chmod",
                &["+x", &format!("bin/{name}")],
                Path::new("/usr/bin:/bin"),
            );
        }
        fs::create_dir_all(dir.join("tools")).unwrap();
        fs::create_dir_all(dir.join("capi")).unwrap();
        fs::create_dir_all(dir.join("perl/lib")).unwrap();
        fs::write(dir.join("tools/lint.sh"), script).unwrap();
        fs::write(dir.join("capi/a.c"), "int a;\n").unwrap();
        fs::write(dir.join("perl/lib/A.pm"), "1;\n").unwrap();
        let probe = Probe { path: bin, dir };
        probe.git(&["init", "-q"]);
        probe.git(&["add", "."]);
        probe.git(&["commit", "-q", "-m", "start"]);
        probe.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        probe
    }

    fn git(&self, args: &[&str]) {
        let out = run(&self.dir, "git", args, &self.path);
        assert!(out.status.success(), "{out:?}");
    }

    fn lint(&self, args: &[&str]) -> (bool, String) {
        let mut all = vec!["tools/lint.sh"];
        all.extend(args);
        let out = run(&self.dir, "sh", &all, &self.path);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn clean_branch_names_no_language() {
    let Some(script) = script_text() else { return };
    let probe = Probe::new("clean", &script, true);
    let (ok, text) = probe.lint(&[]);
    assert!(ok, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(script) = script_text() else { return };
    let probe = Probe::new("new", &script, true);
    fs::write(probe.dir.join("perl/lib/New.pm"), "1;\n").unwrap();
    let (ok, text) = probe.lint(&[]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    let Some(script) = script_text() else { return };
    let probe = Probe::new("finding", &script, true);
    fs::write(probe.dir.join("capi/a.c"), "int a; /* FINDING */\n").unwrap();
    let (ok, text) = probe.lint(&[]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
    assert!(!text.contains("lint: perl"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(script) = script_text() else { return };
    let probe = Probe::new("missing", &script, false);
    let (ok, text) = probe.lint(&["capi"]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
}
