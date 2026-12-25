//! Given the documented functions, when the validation report is read, then each function is in the
//! report or in `NOT_IN_REPORT` with a reason.

/// Documented functions that have no reference rows, each with the reason. A name here must not
/// be in the report.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "Dimension::is_dimensionless",
        "method of the Dimension type: checked by property tests, no reference rows",
    ),
    (
        "Dimension::new",
        "method of the Dimension type: checked by property tests, no reference rows",
    ),
    (
        "Dimension::power",
        "method of the Dimension type: checked by property tests, no reference rows",
    ),
    (
        "Dimension::product",
        "method of the Dimension type: checked by property tests, no reference rows",
    ),
    (
        "Dimension::quotient",
        "method of the Dimension type: checked by property tests, no reference rows",
    ),
    (
        "Echelon::entry",
        "method of the Echelon type: checked by property tests, no reference rows",
    ),
    (
        "Echelon::new",
        "method of the Echelon type: checked by property tests, no reference rows",
    ),
    (
        "Echelon::pivots",
        "method of the Echelon type: checked by property tests, no reference rows",
    ),
    (
        "Echelon::rank",
        "method of the Echelon type: checked by property tests, no reference rows",
    ),
    (
        "Echelon::variables",
        "method of the Echelon type: checked by property tests, no reference rows",
    ),
    (
        "Float::abs",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Float::frexp",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Float::from_f64",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Float::is_finite",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Float::ldexp",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Float::sqrt",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Float::to_f64",
        "method of the Float trait: checked by property tests, no reference rows",
    ),
    (
        "Rational::checked_add",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::checked_div",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::checked_mul",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::checked_neg",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::checked_sub",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::denom",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::from_int",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::is_integer",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::is_zero",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::new",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
    (
        "Rational::numer",
        "method of the Rational type: checked by property tests, no reference rows",
    ),
];

fn documented(page: &str) -> Vec<&str> {
    page.split("\n### ")
        .skip(1)
        .filter_map(|section| section.split_once('\n').map(|(name, _)| name))
        // Uncertainty forms have sections of their own.
        .filter(|name| {
            !name.ends_with("_u")
                && !name.ends_with("_propagate")
                && !name.starts_with("Measured::")
        })
        .collect()
}

fn reported(json: &str) -> Vec<&str> {
    json.split("\"name\":\"")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .collect()
}

fn problems(docs: &[&str], report: &[&str], list: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for name in docs {
        let listed = list.iter().any(|(n, _)| n == name);
        if !report.contains(name) && !listed {
            found.push(format!(
                "{name}: neither in the report nor in NOT_IN_REPORT"
            ));
        }
    }
    for (name, reason) in list {
        if report.contains(name) {
            found.push(format!("{name}: in NOT_IN_REPORT and in the report"));
        }
        if !docs.contains(name) {
            found.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
        if reason.trim().is_empty() {
            found.push(format!("{name}: no reason"));
        }
    }
    found
}

/// Given the committed page and report, when compared, then no function is missing.
#[test]
fn every_documented_function_is_reported_or_listed() {
    let page = include_str!("../docs/pages/functions.md");
    let json = include_str!("../docs/validation-report.json");
    let found = problems(&documented(page), &reported(json), NOT_IN_REPORT);
    assert!(found.is_empty(), "{found:#?}");
}

/// Given a documented function that is nowhere, when checked, then the check fails.
#[test]
fn missing_function_is_a_problem() {
    let found = problems(&["a", "b"], &["a"], &[]);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("b:"));
}

/// Given a name in both the list and the report, or with no reason, when checked, then it fails.
#[test]
fn listed_and_reported_or_unexplained_is_a_problem() {
    assert_eq!(problems(&["a"], &["a"], &[("a", "why")]).len(), 1);
    assert_eq!(problems(&["a"], &[], &[("a", " ")]).len(), 1);
    assert_eq!(problems(&[], &[], &[("a", "why")]).len(), 1);
}

/// Given the report, when read, then each of the 22 added functions is in it.
#[test]
fn added_functions_are_in_the_report() {
    let names = reported(include_str!("../docs/validation-report.json"));
    for name in [
        "archimedes",
        "cauchy",
        "dean",
        "ekman",
        "galilei",
        "hartmann",
        "morton",
        "ohnesorge",
        "rossby",
        "stokes_number",
        "boiling",
        "graetz",
        "jakob",
        "stefan",
        "damkohler",
        "mass_biot",
        "mass_stanton",
        "thiele_modulus",
        "is_repeating_set",
        "pi_value",
        "prototype_value",
        "repeating_by_preference",
    ] {
        assert_eq!(
            names.iter().filter(|n| **n == name).count(),
            if matches!(name, "is_repeating_set" | "repeating_by_preference") {
                1
            } else {
                2
            },
            "{name}"
        );
    }
}
