//! Checks that `.github/workflows/release-ci.yml` tests the unpacked crate package in each of its jobs.
#![cfg(test)]

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(&path).expect("cannot read release-ci.yml")
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text.find(&format!("\n  {name}:")).expect("job not found") + 1;
    let rest = &text[start..];
    let end = rest
        .match_indices("\n\n  ")
        .map(|(i, _)| i)
        .next()
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn every_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
        assert!(
            body.contains("${LIB_CRATE}"),
            "{name}: the crate name is not LIB_CRATE"
        );
    }
}

#[test]
fn native_and_alpine_need_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: no one-file check"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native").to_owned();
    assert!(body.contains("cygpath -u"), "no cygpath");
    assert!(
        body.contains("RUNNER_OS\" = Windows"),
        "cygpath is not limited to Windows"
    );
}

#[test]
fn emulated_job_uses_the_cross_configuration() {
    let text = workflow();
    let body = job(&text, "emulated");
    assert!(body.contains("CROSS_CONFIG"), "no CROSS_CONFIG");
    let cross = fs::read_to_string(format!(
        "{}/../.github/cross.toml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("workflow text");
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(
            cross.contains(&format!("[target.{target}]")),
            "cross.toml lacks {target}"
        );
        assert!(body.contains(target), "job lacks {target}");
    }
    assert_eq!(cross.matches("runner = \"native\"").count(), 2);
}

fn check_capi_test_coverage(text: &str, test_files: &[String]) -> Result<(), String> {
    let command = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"";
    for name in ["native", "musl"] {
        if !job(text, name).contains(command) {
            return Err(format!("{name}: C package test command is missing"));
        }
    }
    let emulated = job(text, "emulated");
    if !emulated.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"") {
        return Err("emulated: C package test command is missing".into());
    }
    if test_files.is_empty() {
        return Err("no C package Rust integration tests found".into());
    }
    Ok(())
}

fn capi_test_files() -> Vec<String> {
    let path = format!("{}/tests", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = fs::read_dir(path)
        .expect("cannot read C tests")
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            (path.extension().is_some_and(|extension| extension == "rs"))
                .then(|| path.file_name()?.to_str().map(str::to_owned))
                .flatten()
        })
        .collect();
    files.sort();
    files
}

#[test]
fn every_capi_test_file_is_covered_by_platform_jobs() {
    check_capi_test_coverage(&workflow(), &capi_test_files()).unwrap();
}

#[test]
fn coverage_check_fails_when_platform_commands_are_removed() {
    let old_workflow = workflow()
        .replace("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"", "")
        .replace(
            "cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
            "",
        );
    assert!(check_capi_test_coverage(&old_workflow, &capi_test_files()).is_err());
}
