//! The `_propagate` exports of the C library, proved by the C99 program of
//! `capi/tests/dimensional_propagate/`. The Rust side builds the static library, writes the
//! export table from the reference rows and the header, compiles the C program and runs a scenario.
#![cfg(test)]
use core::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Once;
use std::time::Instant;

const DIR: &str = "capi/tests/dimensional_propagate";
const REFERENCE: &str = "tests/data/uncertain_reference.tsv";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn work() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dimensional_propagate");
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(program: &mut Command) {
    let output = program.output().unwrap();
    assert!(
        output.status.success(),
        "{program:?} failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The table of exports: one entry for each function of the reference file, with the arity of
/// its rows, a plain-call wrapper and the `_propagate` export named in the header.
fn table() -> String {
    let header =
        fs::read_to_string(root().join("capi/include/ricemath_dimensional_uncertain.h")).unwrap();
    let reference = fs::read_to_string(root().join(REFERENCE)).unwrap();
    let mut seen = Vec::new();
    let mut out = String::from(
        "struct entry { const char *name; int n; int32_t (*prop)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_dimensional_error_detail *); int (*plain)(const double *, double *); };\n",
    );
    let mut entries = String::new();
    for line in reference.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[0];
        if seen.contains(&name) {
            continue;
        }
        seen.push(name);
        let function = name.rsplit("::").next().unwrap();
        let export = format!("rm_dimensional_{function}_propagate(");
        assert!(header.contains(&export), "{export} is not declared");
        let n = fields[1].split(',').count();
        let args: Vec<_> = (0..n).map(|i| format!("v[{i}]")).collect();
        writeln!(
            out,
            "static int plain_{function}(const double *v, double *o) {{ return rm_dimensional_{function}({}, o, NULL); }}",
            args.join(", ")
        )
        .unwrap();
        writeln!(
            entries,
            "    {{\"{name}\", {n}, rm_dimensional_{function}_propagate, plain_{function}}},"
        )
        .unwrap();
    }
    write!(
        out,
        "static const struct entry TABLE[] = {{\n{entries}}};\n"
    )
    .unwrap();
    out
}

fn build() -> PathBuf {
    static ONCE: Once = Once::new();
    let dir = work();
    let exe = dir.join("main");
    ONCE.call_once(|| {
        let lib_target = dir.join("lib-target");
        run(Command::new("cargo")
            .args([
                "rustc",
                "--offline",
                "--locked",
                "-p",
                "ricemath-dimensional-capi",
            ])
            .args(["--lib", "--crate-type", "staticlib", "--target-dir"])
            .arg(&lib_target)
            .current_dir(root()));
        fs::write(dir.join("table.h"), table()).unwrap();
        run(Command::new("cc")
            .args([
                "-std=c99",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "-pthread",
            ])
            .arg("-I")
            .arg(root().join("capi/include"))
            .arg("-I")
            .arg(&dir)
            .arg(root().join(DIR).join("main.c"))
            .arg(lib_target.join("debug/libricemath_dimensional_capi.a"))
            .args(["-ldl", "-lm", "-o"])
            .arg(&exe));
    });
    exe
}

fn scenario(name: &str) {
    let exe = build();
    let start = Instant::now();
    run(Command::new(exe).arg(name).arg(root().join(REFERENCE)));
    assert!(start.elapsed().as_secs() < 60);
}

#[test]
fn replay_propagation_reference() {
    // Given each reference row, when replayed, then nominal bits equal the plain call.
    scenario("replay");
}

#[test]
fn propagate_covariance() {
    scenario("covariance");
}

#[test]
fn warn_at_input_limits() {
    scenario("limits");
}

#[test]
fn resolve_correlated_corners() {
    scenario("corners");
}

#[test]
fn isolate_jumps() {
    scenario("jumps");
}

#[test]
fn reject_invalid_propagation_inputs() {
    scenario("invalid");
}

#[test]
fn concurrent_propagation() {
    scenario("threads");
}

#[test]
fn verify_propagation_guardrails() {
    // The gate counts the new exports against the hand-written header.
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("ricemath_dimensional_uncertain.h | LC_ALL=C sort"));
    let header =
        fs::read_to_string(root().join("capi/include/ricemath_dimensional_uncertain.h")).unwrap();
    assert_eq!(header.matches("int32_t rm_dimensional_").count(), 42);
}
