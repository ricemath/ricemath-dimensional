//! Checks `.github/workflows/c-release.yml` and the prebuilt archive section of `docs/c-api.md`.

use std::fs;

fn read(path: &str) -> Result<String, String> {
    let full = format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&full).map_err(|e| format!("cannot read {full}: {e}"))
}

fn check_workflow(text: &str) -> Result<(), String> {
    for needle in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !text.contains(needle) {
            return Err(format!("missing {needle}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    let release = text.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
        return Err("release job not gated on tag push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() -> Result<(), String> {
    check_workflow(&read(".github/workflows/c-release.yml")?)
}

#[test]
fn workflow_fails_without_push_gate() -> Result<(), String> {
    let bad =
        read(".github/workflows/c-release.yml")?.replace("github.event_name == 'push'", "true");
    assert!(check_workflow(&bad).is_err());
    Ok(())
}

#[test]
fn workflow_fails_with_unpinned_action() -> Result<(), String> {
    let bad = read(".github/workflows/c-release.yml")?.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v4",
    );
    assert!(check_workflow(&bad).is_err());
    Ok(())
}

#[test]
fn docs_have_prebuilt_section() -> Result<(), String> {
    let docs = read("docs/c-api.md")?;
    assert!(docs.contains("## Prebuilt archives"));
    assert!(docs.contains("https://github.com/ricemath/ricemath-dimensional/releases"));
    assert!(docs.contains("ricemath-dimensional-capi-<version>-<target>"));
    assert!(docs.contains("sha256sum -c SHA256SUMS.txt"));
    Ok(())
}
