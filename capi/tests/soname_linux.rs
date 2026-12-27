//! Checks on Linux that the shared C library names itself with a SONAME, and that a program linked
//! with the full path of the file records only the short name.
#![cfg(all(test, target_os = "linux"))]

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_dimensional_capi.so";

fn built_shared_library() -> Result<PathBuf, String> {
    // Given a stale file in target/, when the test runs, then it builds the library itself first.
    let build = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", "ricemath-dimensional-capi"])
        .status()
        .map_err(|e| format!("cargo build must run: {e}"))?;
    if !build.success() {
        return Err("cargo build -p ricemath-dimensional-capi failed".to_owned());
    }
    let root = env::var_os("CARGO_TARGET_DIR").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
        },
        PathBuf::from,
    );
    let candidate = root.join("debug").join(SHORT_NAME);
    if candidate.is_file() {
        Ok(candidate)
    } else {
        Err(format!("no {} after the build", candidate.display()))
    }
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf must run: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn shared_library_has_soname() -> Result<(), String> {
    let lib = built_shared_library()?;
    let dynamic = readelf_dynamic(&lib)?;
    let expected = format!("Library soname: [{SHORT_NAME}]");
    assert!(
        dynamic.contains(&expected),
        "SONAME of {} is not {SHORT_NAME}:\n{dynamic}",
        lib.display()
    );
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), String> {
    let lib = built_shared_library()?;
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let exe = out_dir.join("soname-check");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let smoke = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(&include)
        .arg(&smoke)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-lm")
        .arg("-ldl")
        .arg("-lpthread")
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("cc must run: {e}"))?;
    assert!(status.success(), "linking by full path failed");

    let needed = needed_entries(&readelf_dynamic(&exe)?);
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED has no {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED holds a path: {needed:?}"
    );
    Ok(())
}
