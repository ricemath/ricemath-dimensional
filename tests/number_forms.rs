//! Number forms keep exact inputs exact and preserve the plain API.

use ricemath_dimensional::{Error, Fraction, froude, froude_ratio, mach_ratio, reynolds_ratio};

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
