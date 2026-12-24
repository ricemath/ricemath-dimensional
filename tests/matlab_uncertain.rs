//! Measured inputs of the MATLAB functions: builds the MEX gateway, runs the Octave test
//! `matlab/tests/test_uncertain.m` (reference rows, errors, warnings) and checks the page.

use std::fs;
use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn tool_present(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .map_or(false, |out| out.status.success())
}

#[test]
fn measured_inputs_of_the_matlab_functions_match_the_reference() {
    if !tool_present("octave") || !tool_present("mkoctfile") {
        println!("SKIPPED: octave or mkoctfile is missing");
        return;
    }
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-dimensional-capi",
        ])
        .current_dir(root())
        .output()
        .expect("build capi");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let out_dir = root().join("target/matlab-uncertain");
    fs::create_dir_all(&out_dir).expect("make output folder");
    let mex = Command::new("mkoctfile")
        .args([
            "--mex",
            "-Icapi/include",
            "-Imatlab/src",
            "-Imatlab/generated",
        ])
        .arg("matlab/src/mex_core.c")
        .arg("target/release/libricemath_dimensional_capi.a")
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(out_dir.join("ricemath_dimensional_mex.mex"))
        .env("CFLAGS", "-std=c99 -Wall -Wextra -Werror")
        .current_dir(root())
        .output()
        .expect("run mkoctfile");
    assert!(
        mex.status.success(),
        "{}",
        String::from_utf8_lossy(&mex.stderr)
    );
    let script = format!(
        "addpath('matlab/src', 'matlab/generated', '{}'); \
         [passed, total] = test('matlab/tests/test_uncertain.m', 'quiet'); \
         exit(passed ~= total);",
        out_dir.display()
    );
    let run = Command::new("octave")
        .args([
            "--no-gui",
            "--no-window-system",
            "--norc",
            "--quiet",
            "--eval",
            &script,
        ])
        .current_dir(root())
        .output()
        .expect("run octave");
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn matlab_page_shows_plain_use_then_measured_inputs() {
    let page = fs::read_to_string(root().join("docs/matlab.md")).expect("read page");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page.find("## Measured inputs").expect("measured inputs");
    assert!(quick < measured);
    let plain = &page[quick..measured];
    assert!(!plain.to_lowercase().contains("uncertain"));
    let section = &page[measured..page.find("## Functions").expect("functions")];
    for text in [
        "Plain calls do not change",
        "independent",
        "gradient",
        "covariance",
        "near_limit",
        "std_dev",
        "RiceMath Uncertain",
        "indistinguishable",
    ] {
        assert!(section.contains(text), "missing {text}");
    }
}
