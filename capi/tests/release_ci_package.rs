//! Checks that `.github/workflows/release-ci.yml` tests the unpacked crate package in each of its jobs.

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let start = text
        .find(&format!("\n  {name}:"))
        .unwrap_or_else(|| panic!("no job {name}"))
        + 1;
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
    .unwrap();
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
