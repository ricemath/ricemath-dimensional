//! Number forms keep exact inputs exact and preserve the plain API.

#[path = "tool_present/mod.rs"]
mod tool_present;

use ricemath_dimensional::{
    Error, ExactNumber, Fraction, froude, froude_ratio, mach_ratio, reynolds_ratio,
};

#[test]
fn integers_that_f64_cannot_hold_are_refused() {
    // Given an exact input, when it is converted to f64, then only exact values are accepted.
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &std::path::Path, args: &[&str]) -> (bool, String) {
    let run = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    // Given a new function, when checked, then the missing row and its open cells are named.
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        println!("SKIPPED: tools/ is absent from the package");
        return;
    }
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = std::fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    std::fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    std::fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn lists_have_examples_and_reasons_without_placeholders() {
    // Given the form lists, when read, then every missing form has a reason and no cell is `?`.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !folder.is_dir() {
        println!("SKIPPED: docs/number-forms/ is absent from the package");
        return;
    }
    let mut count = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "tsv") {
            continue;
        }
        for row in std::fs::read_to_string(&path).unwrap().lines().skip(1) {
            if row.starts_with('#') {
                continue;
            }
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: {row}", path.display());
            assert!(!cells.contains(&"?"), "{}: {row}", path.display());
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "missing reason: {row}");
            }
            if cells[1] == "yes" {
                assert!(!cells[7].is_empty(), "missing example: {row}");
            }
            count += 1;
        }
    }
    assert!(count > 0, "the lists contain no functions");
}

#[test]
fn exact_forms_accept_integer_widths_and_keep_fractional_results() {
    // Given integer and ratio inputs, when evaluated, then the quotient remains exact.
    assert_eq!(mach_ratio(1_i32, 3_i64), Ok(Fraction::new(1, 3).unwrap()));
    assert_eq!(mach_ratio(1_u32, 3_u64), Ok(Fraction::new(1, 3).unwrap()));
    assert_eq!(
        reynolds_ratio((3_i64, 2_i64), 2_i64, (1_i64, 3_i64), 2_u64),
        Ok(Fraction::new(1, 2).unwrap())
    );
    let wide = 9_007_199_254_740_993_i64;
    assert_eq!(mach_ratio(wide, wide), Ok(Fraction::ONE));
}

#[test]
fn exact_forms_keep_input_rules_and_detect_arithmetic_overflow() {
    // Given invalid inputs or excessive exact products, when evaluated, then errors remain explicit.
    assert!(matches!(
        mach_ratio(-1_i32, 0_i32),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(
        mach_ratio((1_i64, 0_i64), 1_i32),
        Err(Error::InvalidInput { name: "v", .. })
    ));
    assert!(matches!(
        reynolds_ratio(i64::MAX, i64::MAX, i64::MAX, 1_i32),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn rounded_forms_match_plain_bits_and_refuse_inexact_integers() {
    // Given a square-root definition, when ratios are converted, then plain result bits agree.
    let ratio = froude_ratio((3_i64, 2_i64), 2_i64, (9_i64, 2_i64)).unwrap();
    assert_eq!(
        ratio.to_bits(),
        froude(1.5_f64, 2.0, 4.5).unwrap().to_bits()
    );
    assert!(matches!(
        froude_ratio(9_007_199_254_740_993_i64, 2_i32, 1_i32),
        Err(Error::InvalidInput { name: "v", .. })
    ));
}
