//! Fortran measured generics: the Rust side builds the C static library, compiles the Fortran
//! module with the checks of `tests/fortran/measured_checks.f90` and a driver made from the
//! reference rows of `tests/data/uncertain_reference.tsv`, runs them, and checks the page.
//! Each test skips with a message when `gfortran` is not installed.
#![cfg(test)]
use core::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod tool_present;
use std::sync::Once;
use std::time::Instant;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).expect(path)
}

fn have_fortran() -> bool {
    Command::new("gfortran").arg("--version").output().is_ok()
}

fn run(program: &mut Command) -> String {
    let output = program.output().unwrap();
    assert!(
        output.status.success(),
        "{program:?} failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn work() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dimensional_fortran");
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn library() -> PathBuf {
    static ONCE: Once = Once::new();
    let target = work().join("lib-target");
    ONCE.call_once(|| {
        run(Command::new("cargo")
            .args([
                "rustc",
                "--offline",
                "--locked",
                "-p",
                "ricemath-dimensional-capi",
            ])
            .args(["--lib", "--crate-type", "staticlib", "--target-dir"])
            .arg(&target)
            .current_dir(root()));
    });
    target.join("debug/libricemath_dimensional_capi.a")
}

fn compile(main: &str, name: &str) -> PathBuf {
    let dir = work().join(name);
    fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("main");
    let src = root().join("fortran/src");
    run(Command::new("gfortran")
        .args(["-Wall", "-Werror", "-J"])
        .arg(&dir)
        .arg(src.join("ricemath_dimensional.f90"))
        .arg(src.join("ricemath_dimensional_measured.f90"))
        .arg(main)
        .arg(library())
        .args(["-ldl", "-lm", "-lpthread", "-o"])
        .arg(&exe));
    exe
}

fn timed(exe: &PathBuf) -> String {
    let start = Instant::now();
    let out = run(&mut Command::new(exe));
    assert!(start.elapsed().as_secs() < 60);
    out
}

fn literal(text: &str) -> String {
    let t = text.trim();
    if t.contains('.') || t.contains('e') {
        format!("{t}_c_double")
    } else {
        format!("{t}.0_c_double")
    }
}

/// A driver that calls each reference row through the plain and the measured generic.
fn driver() -> String {
    let reference = read("tests/data/uncertain_reference.tsv");
    let mut body = String::new();
    for (index, line) in reference
        .lines()
        .filter(|l| !l.starts_with('#'))
        .enumerate()
    {
        let f: Vec<_> = line.split('\t').collect();
        let name = f[0].rsplit("::").next().unwrap();
        let values: Vec<_> = f[1].split(',').map(literal).collect();
        let sds: Vec<_> = f[2].split(',').map(literal).collect();
        let n = values.len();
        let rho = literal(f[3]);
        let args: Vec<_> = (0..n)
            .map(|i| format!("measured({}, {})", values[i], sds[i]))
            .collect();
        writeln!(
            body,
            "  rows = reshape([({rho}, k = 1, {})], [{n}, {n}])\n  do k = 1, {n}\n    rows(k, k) = 1.0_c_double\n  end do",
            n * n
        )
        .unwrap();
        writeln!(
            body,
            "  s = {name}({}, plain)\n  t = {name}({}, r, rows)\n  u = {name}({}, q)\n  print '(i0,1x,i0,1x,i0,1x,l1,1x,l1,*(1x,es25.17e3))', {index}, s, t, transfer(r%value, 1_c_int64_t) == transfer(plain, 1_c_int64_t), r%std_dev == r%std_dev, r%std_dev, (r%gradient(k), k = 1, {n})",
            values.join(", "),
            args.join(", "),
            args.join(", "),
        )
        .unwrap();
        let _ = writeln!(body, "  if (u /= 0) stop 3");
    }
    let mut decl = String::from(
        "program reference_driver\n  use, intrinsic :: iso_c_binding\n  use ricemath_dimensional_measured\n  implicit none\n  type(measured_result) :: r, q\n  real(c_double) :: plain\n  real(c_double) :: rows(7, 7)\n  integer :: k\n  integer(c_int32_t) :: s, t, u\n",
    );
    decl.push_str(&body.replace("rows = reshape", "rows(1:0,1:0) = 0\n  rows = reshape"));
    decl.push_str("end program reference_driver\n");
    decl
}

#[test]
fn plain_and_measured_checks_run() {
    // Given the checks program, when run, then every Fortran check passes.
    if !have_fortran() {
        eprintln!("SKIPPED: gfortran not installed");
        return;
    }
    let exe = compile(
        root()
            .join("tests/fortran/measured_checks.f90")
            .to_str()
            .unwrap(),
        "checks",
    );
    assert!(timed(&exe).contains("measured_checks ok"));
}

#[test]
fn reference_rows_match() {
    // Given the reference rows, when run with the correlation supplied and omitted, then the
    // values, deviations and gradients match and the nominal bits equal the plain call.
    if !have_fortran() {
        eprintln!("SKIPPED: gfortran not installed");
        return;
    }
    let reference = read("tests/data/uncertain_reference.tsv");
    let rows: Vec<_> = reference.lines().filter(|l| !l.starts_with('#')).collect();
    let main = work().join("driver.f90");
    // Dimension of the matrix is the arity of the row, so each row gets its own shape.
    let text = driver()
        .replace(
            "real(c_double) :: rows(7, 7)",
            "real(c_double), allocatable :: rows(:, :)",
        )
        .replace(
            "rows(1:0,1:0) = 0\n  rows = reshape",
            "if (allocated(rows)) deallocate (rows)\n  rows = reshape",
        );
    fs::write(&main, text).unwrap();
    let exe = compile(main.to_str().unwrap(), "driver");
    let out = timed(&exe);
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), rows.len());
    for (line, row) in lines.iter().zip(&rows) {
        let f: Vec<_> = row.split('\t').collect();
        let got: Vec<_> = line.split_whitespace().collect();
        assert_eq!(got[1], "0", "{row}");
        assert_eq!(got[2], "0", "{row}");
        assert_eq!(got[3], "T", "nominal bits: {row}");
        let rtol: f64 = f[6].parse().unwrap();
        let sd: f64 = got[5].parse().unwrap();
        let want: f64 = f[5].parse().unwrap();
        assert!(
            (sd - want).abs() <= rtol * want.abs().max(f64::MIN_POSITIVE),
            "sd {row}: {sd}"
        );
        for (g, w) in got[6..].iter().zip(f[4].split(',')) {
            let g: f64 = g.parse().unwrap();
            let w: f64 = w.parse().unwrap();
            assert!(
                (g - w).abs() <= rtol * w.abs().max(f64::MIN_POSITIVE),
                "grad {row}: {g}"
            );
        }
    }
}

#[test]
fn generated_module_is_current() {
    // Given the generator, when run in check mode, then the committed module is current.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/fortran/gen_measured.py"))
        .arg("--check")
        .status()
        .unwrap();
    assert!(
        status.success(),
        "fortran/src/ricemath_dimensional_measured.f90 is not current"
    );
}

#[test]
fn plain_module_is_unchanged() {
    // Given the plain module, when read, then it names no measured type and needs no new module.
    let plain = read("fortran/src/ricemath_dimensional.f90");
    assert!(!plain.contains("measured"));
    assert!(!plain.contains("propagate"));
    let measured = read("fortran/src/ricemath_dimensional_measured.f90");
    assert_eq!(
        measured.matches("bind(C, name=\"rm_dimensional_").count(),
        42
    );
    assert!(read("fortran/fpm.toml").contains("source-dir = \"src\""));
}

#[test]
fn page_plain_example_first_then_measured_section() {
    let page = read("fortran/README.md");
    let plain = page.find("## Example").expect("plain example");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(plain < measured);
    assert!(
        !page[..measured].contains("std_dev"),
        "plain text has no uncertainty"
    );
    let section = &page[measured..];
    for word in ["note_text", "near_limit", "measured(", "corr"] {
        assert!(section.contains(word), "{word}");
    }
    assert!(section.contains("plain calls do not change"));
}
