//! The fixture reader, the decoders and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows: the rows of `tests/fixtures/values.tsv`
//! (f64) or `values_f32.tsv` (f32) for a float function, and the rows of
//! `tests/fixtures/exact.tsv` for an exact function (call it with `T = f64`). The rules of the
//! routes O, X and P are written in the header of each fixture file and in the doc of
//! [`replay`]. The helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that the helper rejects wrong
//! results.
//!
//! A function under test is given as a closure of the arguments of the row: `a` (the float
//! arguments, empty for an exact row) and `s` (the argument text of the row). A float function
//! returns [`Out::Value`]; an exact function returns [`Out::Text`], the text form of its result
//! in the layout of `PLAN.md`, section "Fixture layout". The decoders [`ints`] and
//! [`variables`] read the argument text; [`join`] writes the text of a result. Examples:
//! `|a, _| reynolds(a[0], a[1], a[2], a[3]).map(Out::Value)`,
//! `|_, s| rank(&common::variables(s).0).map(|r| Out::Text(r.to_string()))`.
//!
//! Every item here is reachable from [`replay`] (it checks the decoders on a fixed probe), so
//! a test file that calls it uses them all (no dead code in any test crate).

use core::fmt::Display;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_dimensional::{Dimension, Error, Float, Rational};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The argument text of the row.
    pub(crate) text: String,
    /// The float arguments as `f64` (exact values of the type); empty in `exact.tsv`.
    pub(crate) args: Vec<f64>,
    /// `None`, or the expected error: `NoValue` or `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O of a float row: the oracle value (rounded to `f64`); NaN otherwise.
    pub(crate) o: f64,
    /// The scale of the bound of a float row.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound of a float row.
    pub(crate) k: f64,
    /// Route X of a float row, where the row has one.
    pub(crate) x: Option<f64>,
    /// Route P of a float row: `up` or `-`.
    pub(crate) mono: String,
    /// The group of the monotonic check.
    pub(crate) group: String,
    /// Route O of an exact row: the value as text; empty otherwise.
    pub(crate) value: String,
    /// Route X of an exact row, where the row has one.
    pub(crate) x_text: Option<String>,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The name of the fixture file of the float type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

fn read(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn float_row(name: &str, l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 9, "{name}: bad row {l:?}");
    let value = f[2] == "-";
    Row {
        function: f[0].to_string(),
        text: f[1].to_string(),
        args: f[1].split(',').map(num).collect(),
        error: (!value).then(|| f[2].to_string()),
        o: if value { num(f[3]) } else { f64::NAN },
        scale: if value { num(f[4]) } else { f64::NAN },
        k: if value { num(f[5]) } else { f64::NAN },
        x: opt(f[6]),
        mono: f[7].to_string(),
        group: f[8].to_string(),
        value: String::new(),
        x_text: None,
    }
}

fn exact_row(l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 5, "exact.tsv: bad row {l:?}");
    let value = f[2] == "-";
    Row {
        function: f[0].to_string(),
        text: f[1].to_string(),
        args: Vec::new(),
        error: (!value).then(|| f[2].to_string()),
        o: f64::NAN,
        scale: f64::NAN,
        k: f64::NAN,
        x: None,
        mono: "-".to_string(),
        group: "-".to_string(),
        value: if value {
            f[3].to_string()
        } else {
            String::new()
        },
        x_text: (f[4] != "-").then(|| f[4].to_string()),
    }
}

/// Reads every data row of the float fixture file of the type `T` (the `#` lines are the
/// header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = read(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines.map(|l| float_row(name, l)).collect()
}

/// Reads every data row of `exact.tsv`.
pub(crate) fn exact_rows() -> Vec<Row> {
    let text = read("exact.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\tvalue\tx"),
        "exact.tsv: column line"
    );
    lines.map(exact_row).collect()
}

/// The integers of an argument text (comma-separated).
pub(crate) fn ints(s: &str) -> Vec<i64> {
    s.split(',')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("not an integer {v:?}: {e}"))
        })
        .collect()
}

/// Decodes the argument text of a matrix row: `n`, the 7 exponents of each of the `n`
/// variables, then the other integers of the row (returned as the second value).
pub(crate) fn variables(s: &str) -> (Vec<Dimension>, Vec<i64>) {
    let v = ints(s);
    let n = usize::try_from(v[0]).unwrap();
    let dims = v[1..=7 * n]
        .chunks_exact(7)
        .map(|c| {
            let mut d = Dimension::DIMENSIONLESS;
            for (slot, &e) in d.exponents.iter_mut().zip(c) {
                *slot = i32::try_from(e).unwrap();
            }
            d
        })
        .collect();
    (dims, v[7 * n + 1..].to_vec())
}

/// The comma-separated text of a list of values (integers or [`Rational`] values).
pub(crate) fn join<D: Display>(items: &[D]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// The result of a function under test.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Out<T> {
    /// The value of a float function.
    Value(T),
    /// The text form of the result of an exact function.
    Text(String),
}

/// Checks the decoders on a fixed probe (this keeps every decoder in use in each test crate).
fn check_decoders() {
    let (d, rest) = variables("2,1,-1,-2,0,0,0,0,0,1,0,0,0,0,0,5,-6");
    assert_eq!(d, [Dimension::PRESSURE, Dimension::LENGTH]);
    assert_eq!(rest, [5, -6]);
    let half = Rational::new(-1, 2).unwrap();
    assert_eq!(join(&[Rational::ONE, half]), "1,-1/2");
    assert_eq!(join(&ints("3,-4")), "3,-4");
    let kinds: [Out<f64>; 2] = [Out::Value(1.0), Out::Text("1".to_string())];
    assert_ne!(kinds[0], kinds[1]);
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O of a float function, in units of `eps * scale + tiny` of
    /// its row (the bound is `k`); 0 for an exact function.
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

fn error_matches<T>(want: &str, got: &Result<Out<T>, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// The checks of one float value row; failures go to `failures`.
fn float_checks<T: Float>(
    r: &Row,
    y: f64,
    report: &mut Report,
    last: &mut HashMap<String, (f64, f64)>,
    failures: &mut Vec<String>,
    at: &str,
) {
    let unit = T::EPSILON.to_f64() * r.scale + T::MIN_POSITIVE.to_f64();
    let bound = r.k * unit;
    report.worst = report.worst.max((y - r.o).abs() / unit);
    if !within((y - r.o).abs(), bound) {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
            r.o,
            (y - r.o).abs()
        ));
    }
    if let Some(x) = r.x {
        report.x_rows += 1;
        if !within((y - x).abs(), bound + (x - r.o).abs()) {
            failures.push(format!("{at}: route X: got {y:e}, float64 {x:e}"));
        }
    }
    if r.mono == "up" {
        if let Some(&(py, pb)) = last.get(&r.group) {
            if !within(py - y, 2.0 * bound.max(pb)) {
                failures.push(format!("{at}: route P: not up: {py:e} then {y:e}"));
            }
        }
        last.insert(r.group.clone(), (y, bound));
    }
}

/// The checks of one exact value row; failures go to `failures`.
fn exact_checks(r: &Row, s: &str, report: &mut Report, failures: &mut Vec<String>, at: &str) {
    if s != r.value {
        failures.push(format!("{at}: route O: got {s:?}, oracle {:?}", r.value));
    }
    if let Some(x) = &r.x_text {
        report.x_rows += 1;
        if s != x && !s.starts_with(&format!("{x},")) {
            failures.push(format!("{at}: route X: got {s:?}, independent {x:?}"));
        }
    }
}

/// Replays every row of `function` through `f(a, s)`, in the type `T`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - A float row (`values.tsv` or `values_f32.tsv`), route O: `|y - o| <= k * (eps * scale +
///   tiny)` (`tiny` the smallest normal value of `T`); route X: `|y - x| <= bound + |x - o|`
///   where the row has an `x`; route P, column `mono` `up`: over the rows of one `group` in
///   the order of the file, no step down larger than `2 * bound` (the larger bound of the two
///   rows).
/// - An exact row (`exact.tsv`, used when the float file has no row of `function`): route O:
///   the text equals the column `value`; route X: the text equals the column `x` or starts
///   with it and a comma.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Report
where
    T: Float,
    F: Fn(&[T], &str) -> Result<Out<T>, Error>,
{
    check_decoders();
    let mut all: Vec<Row> = rows::<T>()
        .into_iter()
        .filter(|r| r.function == function)
        .collect();
    let file = if all.is_empty() {
        all = exact_rows()
            .into_iter()
            .filter(|r| r.function == function)
            .collect();
        "exact.tsv"
    } else {
        file_of::<T>()
    };
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in &all {
        report.rows += 1;
        let at = format!("{file} {function}({})", r.text);
        let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
        let got = f(&a, &r.text);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(Out::Value(y)) if r.value.is_empty() => {
                float_checks::<T>(r, y.to_f64(), &mut report, &mut last, &mut failures, &at);
            }
            Ok(Out::Text(s)) if !r.value.is_empty() => {
                exact_checks(r, &s, &mut report, &mut failures, &at);
            }
            other => failures.push(format!("{at}: wrong kind of result: {other:?}")),
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
