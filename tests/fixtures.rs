//! Checks of the fixture files themselves: the files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use std::collections::HashMap;

use common::{Out, Row, exact_rows, rows};
use ricemath_dimensional::{Error, Float};

const FLOAT_PLAN: [&str; 24] = [
    "biot",
    "bond",
    "capillary",
    "eckert",
    "euler",
    "fourier",
    "froude",
    "grashof",
    "knudsen",
    "lewis",
    "mach",
    "mass_peclet",
    "nusselt",
    "peclet",
    "prandtl",
    "rayleigh",
    "reynolds",
    "reynolds_kinematic",
    "richardson",
    "schmidt",
    "sherwood",
    "stanton",
    "strouhal",
    "weber",
];

const EXACT_PLAN: [&str; 9] = [
    "catalog",
    "default_repeating",
    "find",
    "format_dimension",
    "nullspace_basis",
    "parse_dimension",
    "pi_groups",
    "product_dimension",
    "rank",
];

fn names(all: Vec<Row>) -> Vec<String> {
    let mut v: Vec<String> = all.into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn the_files_hold_the_plan() {
    assert_eq!(names(rows::<f64>()), FLOAT_PLAN, "values.tsv");
    assert_eq!(names(rows::<f32>()), FLOAT_PLAN, "values_f32.tsv");
    assert_eq!(names(exact_rows()), EXACT_PLAN, "exact.tsv");
}

fn check_error(r: &Row) {
    let e = r.error.as_deref().unwrap_or("");
    assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for r in rows::<f64>().iter().chain(&rows::<f32>()) {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert!(r.scale >= r.o.abs(), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            check_error(r);
        }
    }
    for r in exact_rows() {
        if r.error.is_none() {
            assert!(!r.value.is_empty(), "{r:?}");
        } else {
            assert!(r.value.is_empty() && r.x_text.is_none(), "{r:?}");
            check_error(&r);
        }
    }
}

fn has(all: &[Row], function: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter().any(|r| r.function == function && test(r))
}

/// The hard cases of `PLAN.md` have rows: factors whose plain product overflows or underflows
/// `f32` while the value is moderate; an overflow of the value (`NoValue`); a zero factor
/// (exact 0); sixteen variables and exponents of 16; rank 0 and rank 7; fractional pi
/// exponents; the extremes of `i32` in the text form.
#[test]
fn the_hard_cases_have_rows() {
    let f32_rows = rows::<f32>();
    let moderate = |r: &Row| r.error.is_none() && r.o.abs() > 1e-3 && r.o.abs() < 1e6;
    assert!(has(&f32_rows, "reynolds", |r| {
        moderate(r) && r.args[0] * r.args[1] > 3.5e38
    }));
    assert!(has(&f32_rows, "reynolds", |r| {
        moderate(r) && r.args[0] * r.args[1] < 1e-45
    }));
    for all in [&rows::<f64>(), &f32_rows] {
        assert!(has(all, "grashof", |r| r.error.as_deref() == Some("NoValue")));
        assert!(has(all, "reynolds", |r| r.error.is_none() && r.o == 0.0));
        assert!(has(all, "eckert", |r| {
            r.error.as_deref() == Some("InvalidInput:dt")
        }));
    }
    let ex = exact_rows();
    assert!(has(&ex, "rank", |r| r.text.starts_with("16,")
        && r.error.is_none()));
    assert!(has(&ex, "rank", |r| r.value == "0"));
    assert!(has(&ex, "rank", |r| r.value == "7"));
    assert!(has(&ex, "pi_groups", |r| r.value.contains('/')));
    assert!(has(&ex, "format_dimension", |r| r
        .value
        .contains("^-2147483648")));
    assert!(has(&ex, "parse_dimension", |r| r.error.as_deref()
        == Some("NoValue")));
    assert!(has(&ex, "product_dimension", |r| r.error.as_deref()
        == Some("NoValue")));
}

/// The oracle replays itself: a lookup of the fixture values passes every row of `knudsen`
/// and of `find` (this also keeps every helper of `tests/common/` in use in this test file).
#[test]
fn the_oracle_replays() {
    let table: HashMap<Vec<u64>, Result<f64, String>> = rows::<f64>()
        .into_iter()
        .filter(|r| r.function == "knudsen")
        .map(|r| {
            let v = r.error.clone().map_or(Ok(r.o), Err);
            (r.args.iter().map(|v| v.to_bits()).collect(), v)
        })
        .collect();
    let report = common::replay::<f64, _>("knudsen", |a, _| {
        let key: Vec<u64> = a.iter().map(|v| v.to_f64().to_bits()).collect();
        match table.get(&key) {
            Some(Ok(o)) => Ok(Out::Value(*o)),
            _ => Err(Error::InvalidInput {
                name: if a[0].is_finite() && a[0] > 0.0 {
                    "l"
                } else {
                    "lambda"
                },
                reason: "fixture",
            }),
        }
    });
    assert_eq!(report.counts(), (20, 8, 12));
    let words: HashMap<String, Option<String>> = exact_rows()
        .into_iter()
        .filter(|r| r.function == "find")
        .map(|r| (r.text, r.error.is_none().then_some(r.value)))
        .collect();
    let report = common::replay::<f64, _>("find", |_, s| match words.get(s) {
        Some(Some(v)) => Ok(Out::Text(v.clone())),
        _ => Err(Error::InvalidInput {
            name: "symbol",
            reason: "fixture",
        }),
    });
    assert_eq!(report.counts(), (29, 6, 0));
}
