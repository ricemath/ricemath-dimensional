//! Measured inputs of the Perl functions: runs `perl/t/23-uncertain.t` (reference rows, errors,
//! warnings, seams) and checks that the Perl page shows the measured-input guidance.

use std::fs;
use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn measured_inputs_of_the_perl_functions_match_the_reference() {
    let probe = Command::new("perl").args(["-MTest2::V0", "-e1"]).output();
    if probe.map_or(true, |out| !out.status.success()) {
        println!("SKIPPED: perl or Test2::V0 is missing");
        return;
    }
    let run = Command::new("perl")
        .args(["-Iperl/lib", "perl/t/23-uncertain.t"])
        .current_dir(root())
        .output()
        .expect("run perl");
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{out}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(!out.contains("not ok"), "{out}");
}

#[test]
fn perl_page_shows_plain_use_then_measured_inputs() {
    let page = fs::read_to_string(root().join("docs/perl.md")).expect("read page");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page.find("## Measured inputs").expect("measured inputs");
    assert!(quick < measured);
    let plain = &page[quick..page.find("## Functions").expect("functions")];
    assert!(!plain.to_lowercase().contains("uncertain"));
    let section = &page[measured..page.find("## Accuracy").expect("accuracy")];
    for text in [
        "Plain calls do not change",
        "independent",
        "gradient",
        "covariance",
        "near_limit",
        "std_dev =>",
    ] {
        assert!(section.contains(text), "missing {text}");
    }
}
