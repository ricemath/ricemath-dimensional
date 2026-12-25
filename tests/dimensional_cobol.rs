//! COBOL -U copybook entries: the Rust side builds the C static library, compiles the COBOL
//! programs with `cobc` (the checks, the example and a driver made from the reference rows of
//! `tests/data/uncertain_reference.tsv`), runs them and checks the page.
//! Each test skips with a message when `cobc` is not installed.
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

fn have_cobc() -> bool {
    Command::new("cobc").arg("--version").output().is_ok()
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
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dimensional_cobol");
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

fn compile(source: &str, name: &str) -> PathBuf {
    let exe = work().join(name);
    run(Command::new("cobc")
        .args(["-x", "-free", "-Wall", "-I"])
        .arg(root().join("cobol/copy"))
        .arg("-o")
        .arg(&exe)
        .arg(source)
        .arg(library())
        .args([
            "-fstatic-call",
            "-ldl",
            "-lpthread",
            "-lm",
            "-Q",
            "-Wl,--export-dynamic",
        ]));
    exe
}

fn timed(exe: &PathBuf) -> String {
    let start = Instant::now();
    let out = run(&mut Command::new(exe));
    assert!(start.elapsed().as_secs() < 60);
    out
}

/// A COBOL floating literal with the exact digits of the f64.
fn bits(text: &str) -> u64 {
    text.trim().parse::<f64>().unwrap().to_bits()
}

/// A driver that calls each reference row through the plain call and the `-U` paragraph.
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
        let values: Vec<_> = f[1].split(',').collect();
        let sds: Vec<_> = f[2].split(',').collect();
        let n = values.len();
        let rho = bits(f[3]);
        for i in 0..n {
            for (field, text) in [("UNC-VALUE", values[i]), ("UNC-SD", sds[i])] {
                writeln!(
                    body,
                    "    MOVE {} TO SPECIAL-BITS\n    MOVE SPECIAL-VALUE TO {field}({})",
                    bits(text),
                    i + 1
                )
                .unwrap();
            }
        }
        writeln!(body, "    MOVE {rho} TO SPECIAL-BITS").unwrap();
        for i in 0..n {
            for j in 0..n {
                let cell = i * n + j + 1;
                if i == j {
                    writeln!(body, "    MOVE 1.0 TO UNC-CORR({cell})").unwrap();
                } else {
                    writeln!(body, "    MOVE SPECIAL-VALUE TO UNC-CORR({cell})").unwrap();
                }
            }
        }
        let args: Vec<_> = (1..=n)
            .map(|i| format!("BY VALUE UNC-VALUE({i})"))
            .collect();
        let paragraph = format!("{}-U", name.replace('_', "-").to_uppercase());
        writeln!(
            body,
            "    CALL \"rm_dimensional_{name}\" USING {} BY REFERENCE PLAIN-OUT\n        BY REFERENCE RM-DETAIL RETURNING PLAIN-STATUS\n    MOVE 1 TO UNC-USE-CORR\n    PERFORM {paragraph}\n    MOVE UNC-STATUS TO SAVED-STATUS\n    MOVE UNC-OUT-VALUE TO UNC-OUT\n    MOVE UNC-OUT-SD TO SAVED-SD\n    MOVE 0 TO UNC-USE-CORR\n    PERFORM {paragraph}\n    IF UNC-BITS = PLAIN-BITS MOVE 1 TO BITS-EQ ELSE MOVE 0 TO BITS-EQ END-IF\n    DISPLAY {index} \" \" PLAIN-STATUS \" \" SAVED-STATUS \" \" UNC-STATUS \" \" BITS-EQ WITH NO ADVANCING\n    MOVE SAVED-SD TO SPECIAL-VALUE\n    DISPLAY \" \" SPECIAL-BITS WITH NO ADVANCING",
            args.join(" ")
        )
        .unwrap();
        // The gradient of the call with the correlation is the same as without it for the
        // reference rows only when rho is 0, so the gradient is read from the first call.
        writeln!(body, "    MOVE 1 TO UNC-USE-CORR\n    PERFORM {paragraph}").unwrap();
        for i in 1..=n {
            writeln!(
                body,
                "    MOVE UNC-GRAD({i}) TO SPECIAL-VALUE\n    DISPLAY \" \" SPECIAL-BITS WITH NO ADVANCING"
            )
            .unwrap();
        }
        writeln!(body, "    DISPLAY \" \"").unwrap();
    }
    format!(
        "IDENTIFICATION DIVISION.\nPROGRAM-ID. DRIVER.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nCOPY RMCODES.\nCOPY RMDETAIL.\nCOPY RMUNC.\n01 PLAIN-BITS BINARY-DOUBLE UNSIGNED.\n01 PLAIN-OUT REDEFINES PLAIN-BITS COMP-2.\n01 UNC-BITS BINARY-DOUBLE UNSIGNED.\n01 UNC-OUT REDEFINES UNC-BITS COMP-2.\n01 SPECIAL-BITS BINARY-DOUBLE UNSIGNED.\n01 SPECIAL-VALUE REDEFINES SPECIAL-BITS COMP-2.\n01 PLAIN-STATUS BINARY-LONG.\n01 SAVED-STATUS BINARY-LONG.\n01 SAVED-SD COMP-2.\n01 BITS-EQ BINARY-LONG.\nPROCEDURE DIVISION.\nMAIN-PARAGRAPH.\n{body}    STOP RUN.\n\nCOPY RMUNCALL.\n"
    )
}

#[test]
fn checks_run() {
    // Given the checks program, when run, then every COBOL check passes.
    if !have_cobc() {
        eprintln!("SKIPPED: cobc not installed");
        return;
    }
    let exe = compile(
        root().join("cobol/tests/measured.cob").to_str().unwrap(),
        "measured",
    );
    let out = timed(&exe);
    assert!(out.contains("+0000000000 failures"), "{out}");
}

#[test]
fn example_shows_note_text() {
    // Given the example program, when run, then it succeeds with near_limit naming the input.
    if !have_cobc() {
        eprintln!("SKIPPED: cobc not installed");
        return;
    }
    let exe = compile(
        root().join("cobol/examples/notes.cob").to_str().unwrap(),
        "notes",
    );
    let out = timed(&exe);
    assert!(out.contains("status +0000000000"), "{out}");
    assert!(out.contains("note near_limit: nu"), "{out}");
}

#[test]
fn reference_rows_match() {
    // Given the reference rows, when run with the correlation supplied and omitted, then the
    // values, deviations and gradients match and the nominal bits equal the plain call.
    if !have_cobc() {
        eprintln!("SKIPPED: cobc not installed");
        return;
    }
    let reference = read("tests/data/uncertain_reference.tsv");
    let rows: Vec<_> = reference.lines().filter(|l| !l.starts_with('#')).collect();
    let main = work().join("driver.cob");
    fs::write(&main, driver()).unwrap();
    let exe = compile(main.to_str().unwrap(), "driver");
    let out = timed(&exe);
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), rows.len());
    let close = |got: u64, want: &str, rtol: f64, what: &str, row: &str| {
        let got = f64::from_bits(got);
        let want: f64 = want.parse().unwrap();
        assert!(
            (got - want).abs() <= rtol * want.abs().max(f64::MIN_POSITIVE),
            "{what} {row}: {got}"
        );
    };
    for (line, row) in lines.iter().zip(&rows) {
        let f: Vec<_> = row.split('\t').collect();
        let got: Vec<_> = line.split_whitespace().collect();
        let status = |s: &str| s.parse::<i64>().unwrap();
        assert_eq!(status(got[1]), 0, "{row}");
        assert_eq!(status(got[2]), 0, "{row}");
        assert_eq!(status(got[3]), 0, "{row}");
        assert_eq!(status(got[4]), 1, "nominal bits: {row} {line}");
        let rtol: f64 = f[6].parse().unwrap();
        close(got[5].parse().unwrap(), f[5], rtol, "sd", row);
        for (g, w) in got[6..].iter().zip(f[4].split(',')) {
            close(g.parse().unwrap(), w, rtol, "grad", row);
        }
    }
}

#[test]
fn generated_copybook_is_current() {
    // Given the generator, when run in check mode, then the committed copybook is current.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .arg("-I")
        .arg(root().join("cobol/tools/gen_measured.py"))
        .arg("--check")
        .status()
        .unwrap();
    assert!(status.success(), "cobol/copy/RMUNCALL.cpy is not current");
}

#[test]
fn plain_programs_are_unchanged() {
    // Given the plain programs and copybooks, when read, then they name nothing measured.
    for path in [
        "cobol/tests/api.cob",
        "cobol/tests/replay.cob",
        "cobol/copy/RMCODES.cpy",
        "cobol/copy/RMDETAIL.cpy",
    ] {
        let text = read(path);
        assert!(!text.contains("UNC-VALUE"), "{path}");
    }
    let all = read("cobol/copy/RMUNCALL.cpy");
    assert_eq!(all.matches("_propagate\"").count(), 42);
}

#[test]
fn page_plain_example_first_then_measured_section() {
    let page = read("cobol/README.md");
    let plain = page.find("## Example").expect("plain example");
    let measured = page.find("## Measured inputs").expect("measured section");
    assert!(plain < measured);
    assert!(
        !page[..measured].contains("std_dev"),
        "plain text has no uncertainty"
    );
    let section = &page[measured..];
    for word in ["NOTE-TEXT-U", "near_limit", "REYNOLDS-U", "UNC-USE-CORR"] {
        assert!(section.contains(word), "{word}");
    }
    assert!(section.contains("plain calls do not change"));
}
