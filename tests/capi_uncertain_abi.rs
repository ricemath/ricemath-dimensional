//! The optional C header `ricemath_dimensional_uncertain.h`: frozen layouts, shared guards,
//! note decoding and the unchanged plain header. Each test compiles the C test program of
//! `capi/tests/uncertain_abi/` with the system compilers.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod tool_present;

const DIR: &str = "capi/tests/uncertain_abi";

fn work_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn run(program: &mut Command) {
    let output = program.output().unwrap();
    assert!(
        output.status.success(),
        "{program:?} failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Build and run main.c as C99 or C++, with the headers in the chosen order.
#[cfg(unix)]
fn build_and_run(name: &str, cpp: bool, other_first: bool) {
    if !tool_present::tool_present(if cpp { "c++" } else { "cc" }, "--version")
        || !tool_present::tool_present("cc", "--version")
    {
        return;
    }
    let dir = work_dir(name);
    let lib = dir.join("other_lib.o");
    run(Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            "capi/include",
            "-I",
            DIR,
            "-c",
        ])
        .arg(format!("{DIR}/other_lib.c"))
        .arg("-o")
        .arg(&lib));
    let exe = dir.join("main");
    let mut compiler = Command::new(if cpp { "c++" } else { "cc" });
    compiler.args(if cpp {
        ["-std=c++11", "-x", "c++"]
    } else {
        ["-std=c99", "-x", "c"]
    });
    compiler.args([
        "-Wall",
        "-Wextra",
        "-Werror",
        "-I",
        "capi/include",
        "-I",
        DIR,
    ]);
    if !cpp {
        compiler.arg("-pedantic");
    }
    if other_first {
        compiler.arg("-DORDER_OTHER_FIRST");
    }
    run(compiler
        .arg(format!("{DIR}/main.c"))
        .args(["-x", "none"])
        .arg(&lib)
        .arg("-o")
        .arg(&exe));
    run(&mut Command::new(&exe));
}

#[cfg(unix)]
#[test]
fn plain_header_remains_unchanged() {
    let plain = fs::read_to_string("capi/include/ricemath_dimensional.h").unwrap();
    assert!(!plain.contains("measured"));
    assert!(!plain.contains("uncertain"));
    assert!(!plain.contains("note_text"));
    // The generator still reproduces the plain header byte for byte.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    run(Command::new("python3").args(["-I", "tools/gen_capi.py", "--check"]));
}

#[test]
#[cfg(unix)]
fn frozen_measured_layouts_c99() {
    build_and_run("c99_forward", false, false);
}

#[test]
#[cfg(unix)]
fn shared_measured_types_in_either_order_c99() {
    build_and_run("c99_reverse", false, true);
}

#[test]
#[cfg(unix)]
fn shared_measured_types_cpp_both_orders() {
    build_and_run("cpp_forward", true, false);
    build_and_run("cpp_reverse", true, true);
}

#[test]
fn existing_error_numbers_are_kept_and_new_ones_are_distinct() {
    // The numbers are read from the headers; main.c checks them as well.
    let plain = fs::read_to_string("capi/include/ricemath_dimensional.h").unwrap();
    for (name, number) in [
        ("INVALID_INPUT", 1),
        ("NO_VALUE", 2),
        ("NULL_POINTER", 3),
        ("PANIC", 4),
        ("UNKNOWN_ERROR", 5),
    ] {
        assert!(plain.contains(&format!("#define RM_DIMENSIONAL_{name} {number}\n")));
    }
    let optional = fs::read_to_string("capi/include/ricemath_dimensional_uncertain.h").unwrap();
    for (name, number) in [
        ("BAD_STD_DEV", 6),
        ("BAD_CORRELATION", 7),
        ("UNAVAILABLE", 8),
    ] {
        assert!(optional.contains(&format!("#define RM_DIMENSIONAL_{name} {number}\n")));
    }
}
