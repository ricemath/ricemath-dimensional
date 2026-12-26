//! Replay all validation fixtures and write a deterministic JSON report to the first argument.

// Report parsing is fallible; the shared assertion-based helper stays in tests.
mod common {
    use core::fmt::Display;
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::{fs, io};

    use ricemath_dimensional::{Dimension, Error, Float};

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

    fn invalid(message: impl Into<String>) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, message.into())
    }

    fn num(field: &str) -> io::Result<f64> {
        field
            .parse()
            .map_err(|e| invalid(format!("bad number {field:?}: {e}")))
    }

    fn opt(field: &str) -> io::Result<Option<f64>> {
        if field == "-" {
            Ok(None)
        } else {
            num(field).map(Some)
        }
    }

    /// The name of the fixture file of the float type `T`.
    pub(crate) fn file_of<T: Float>() -> &'static str {
        if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        }
    }

    fn read_in(dir: &str, name: &str) -> io::Result<String> {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", dir, name]
            .iter()
            .collect();
        fs::read_to_string(path)
    }

    fn read(name: &str) -> io::Result<String> {
        read_in("fixtures", name)
    }

    fn float_row(name: &str, l: &str) -> io::Result<Row> {
        let f: Vec<&str> = l.split('\t').collect();
        let [function, text, error, oracle, scale, k, x, mono, group] = f.as_slice() else {
            return Err(invalid(format!("{name}: bad row {l:?}")));
        };
        let value = *error == "-";
        Ok(Row {
            function: (*function).to_string(),
            text: (*text).to_string(),
            args: text.split(',').map(num).collect::<io::Result<_>>()?,
            error: (!value).then(|| (*error).to_string()),
            o: if value { num(oracle)? } else { f64::NAN },
            scale: if value { num(scale)? } else { f64::NAN },
            k: if value { num(k)? } else { f64::NAN },
            x: opt(x)?,
            mono: (*mono).to_string(),
            group: (*group).to_string(),
            value: String::new(),
            x_text: None,
        })
    }

    fn exact_row(l: &str) -> io::Result<Row> {
        let f: Vec<&str> = l.split('\t').collect();
        let [function, text, error, result, x] = f.as_slice() else {
            return Err(invalid(format!("exact.tsv: bad row {l:?}")));
        };
        let value = *error == "-";
        Ok(Row {
            function: (*function).to_string(),
            text: (*text).to_string(),
            args: Vec::new(),
            error: (!value).then(|| (*error).to_string()),
            o: f64::NAN,
            scale: f64::NAN,
            k: f64::NAN,
            x: None,
            mono: "-".to_string(),
            group: "-".to_string(),
            value: if value {
                (*result).to_string()
            } else {
                String::new()
            },
            x_text: (*x != "-").then(|| (*x).to_string()),
        })
    }

    /// Reads every data row of the float fixture file of the type `T` (the `#` lines are the
    /// header).
    pub(crate) fn rows<T: Float>() -> io::Result<Vec<Row>> {
        let name = file_of::<T>();
        let text = read(name)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = "function\targs\terror\to\tscale\tk\tx\tmono\tgroup";
        if lines.next() != Some(columns) {
            return Err(invalid(format!("{name}: column line")));
        }
        lines.map(|l| float_row(name, l)).collect()
    }

    /// Reads every data row of `exact.tsv`.
    pub(crate) fn exact_rows() -> io::Result<Vec<Row>> {
        let text = read("exact.tsv")?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\targs\terror\tvalue\tx") {
            return Err(invalid("exact.tsv: column line"));
        }
        lines.map(exact_row).collect()
    }

    /// The integers of an argument text (comma-separated).
    pub(crate) fn ints(s: &str) -> io::Result<Vec<i64>> {
        s.split(',')
            .map(|v| {
                v.parse()
                    .map_err(|e| invalid(format!("not an integer {v:?}: {e}")))
            })
            .collect()
    }

    /// Decode a matrix row, rejecting missing or invalid dimension exponents.
    pub(crate) fn variables(s: &str) -> io::Result<(Vec<Dimension>, Vec<i64>)> {
        let v = ints(s)?;
        let (n, tail) = v
            .split_first()
            .ok_or_else(|| invalid("missing variable count"))?;
        let n = usize::try_from(*n).map_err(|e| invalid(e.to_string()))?;
        let end = n
            .checked_mul(7)
            .ok_or_else(|| invalid("variable count overflow"))?;
        let values = tail
            .get(..end)
            .ok_or_else(|| invalid("missing dimensions"))?;
        let dims = values
            .chunks_exact(7)
            .map(|c| {
                let mut d = Dimension::DIMENSIONLESS;
                for (slot, &e) in d.exponents.iter_mut().zip(c) {
                    *slot = i32::try_from(e).map_err(|e| invalid(e.to_string()))?;
                }
                Ok(d)
            })
            .collect::<io::Result<_>>()?;
        let rest = tail
            .get(end..)
            .ok_or_else(|| invalid("missing remainder"))?;
        Ok((dims, rest.to_vec()))
    }

    /// The comma-separated text of a list of values (integers or `Fraction` values).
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
    pub(crate) fn replay<T, F>(function: &str, f: F) -> io::Result<Report>
    where
        T: Float,
        F: Fn(&[T], &str) -> Result<Out<T>, Error>,
    {
        replay_in(None, function, f)
    }

    /// Replays the rows of `function` from a file of `tests/data/` (`data`), in the layout of the
    /// float fixture file, or in the layout of `exact.tsv` when `exact` is true.
    pub(crate) fn replay_data<T, F>(
        data: &str,
        exact: bool,
        function: &str,
        f: F,
    ) -> io::Result<Report>
    where
        T: Float,
        F: Fn(&[T], &str) -> Result<Out<T>, Error>,
    {
        replay_in(Some((data, exact)), function, f)
    }

    fn data_rows(name: &str, exact: bool) -> io::Result<Vec<Row>> {
        let text = read_in("data", name)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = if exact {
            "function\targs\terror\tvalue\tx"
        } else {
            "function\targs\terror\to\tscale\tk\tx\tmono\tgroup"
        };
        if lines.next() != Some(columns) {
            return Err(invalid(format!("{name}: column line")));
        }
        lines
            .map(|l| {
                if exact {
                    exact_row(l)
                } else {
                    float_row(name, l)
                }
            })
            .collect()
    }

    fn replay_in<T, F>(data: Option<(&str, bool)>, function: &str, f: F) -> io::Result<Report>
    where
        T: Float,
        F: Fn(&[T], &str) -> Result<Out<T>, Error>,
    {
        if let Some((name, exact)) = data {
            let all: Vec<Row> = data_rows(name, exact)?
                .into_iter()
                .filter(|r| r.function == function)
                .collect();
            return replay_rows::<T, F>(name, function, &all, f);
        }
        let mut all: Vec<Row> = rows::<T>()?
            .into_iter()
            .filter(|r| r.function == function)
            .collect();
        let file = if all.is_empty() {
            all = exact_rows()?
                .into_iter()
                .filter(|r| r.function == function)
                .collect();
            "exact.tsv"
        } else {
            file_of::<T>()
        };
        replay_rows::<T, F>(file, function, &all, f)
    }

    fn replay_rows<T, F>(file: &str, function: &str, all: &[Row], f: F) -> io::Result<Report>
    where
        T: Float,
        F: Fn(&[T], &str) -> Result<Out<T>, Error>,
    {
        let mut report = Report::default();
        let mut failures = Vec::new();
        let mut last: HashMap<String, (f64, f64)> = HashMap::new();
        for r in all {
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
        if report.rows == 0 {
            return Err(invalid(format!("{file}: no rows of {function}")));
        }
        if !failures.is_empty() {
            return Err(invalid(format!(
                "{file} {function}: {} failed rows:\n{}",
                failures.len(),
                failures.join("\n")
            )));
        }
        Ok(report)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Given malformed fixture text, when decoded, then parsing returns an error.
        #[test]
        fn given_malformed_rows_when_decoded_then_errors_are_returned() {
            for text in ["", "1\t2", "reynolds\tbad\t-\t0\t0\t16\t-\t-\t-"] {
                assert!(float_row("probe", text).is_err());
            }
            assert!(exact_row("rank\t0").is_err());
            assert!(num("bad").is_err());
            assert!(opt("bad").is_err());
            for text in [
                "",
                "-1",
                "1",
                "9223372036854775807",
                "1,2147483648,0,0,0,0,0,0",
            ] {
                assert!(variables(text).is_err(), "{text}");
            }
        }

        /// Given wrong results or a missing function, when replayed, then replay fails.
        #[test]
        fn given_wrong_results_when_replayed_then_errors_are_returned() {
            assert!(replay::<f64, _>("missing", |_, _| Ok(Out::Value(0.0))).is_err());
            assert!(replay::<f64, _>("reynolds", |_, _| Ok(Out::Value(f64::NAN))).is_err());
            assert!(replay::<f64, _>("reynolds", |_, _| Ok(Out::Text(String::new()))).is_err());
            assert!(replay::<f64, _>("rank", |_, _| Ok(Out::Text("wrong".to_string()))).is_err());
        }
    }
}

use std::io::{self, Write};

use common::{Out, Report};
use ricemath_dimensional::pi::{
    is_repeating_set, pi_value, prototype_value, repeating_by_preference,
};
use ricemath_dimensional::{
    Dimension, Error, MAX_VARIABLES, Fraction, biot, bond, capillary, catalog, default_repeating,
    eckert, euler, find, format_dimension, fourier, froude, grashof, knudsen, lewis, mach,
    mass_peclet, nullspace_basis, nusselt, parse_dimension, peclet, pi_groups, prandtl,
    product_dimension, rank, rayleigh, reynolds, reynolds_kinematic, richardson, schmidt, sherwood,
    stanton, strouhal, weber,
};
use ricemath_dimensional::{Float, forces, heat, mass};

#[derive(Debug)]
struct Entry {
    name: &'static str,
    kind: &'static str,
    report: Report,
}

fn bad_fixture() -> Error {
    Error::InvalidInput {
        name: "fixture",
        reason: "invalid fixture layout",
    }
}

fn index_at(values: &[i64], index: usize) -> Result<usize, Error> {
    usize::try_from(*values.get(index).ok_or_else(bad_fixture)?).map_err(|_| bad_fixture())
}

fn catalog_text(s: &str) -> Result<Out<f64>, Error> {
    let index = s.parse::<usize>().map_err(|_| bad_fixture())?;
    let number = catalog().get(index).ok_or_else(bad_fixture)?;
    let factors = number
        .factors
        .iter()
        .map(|factor| {
            format!(
                "{}:{}:{}",
                factor.name,
                factor.exponent,
                common::join(&factor.dimension.exponents)
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    Ok(Out::Text(format!(
        "{}|{}|{}|{}|{}|{}",
        number.symbol, number.name, number.function, number.definition, number.denominator, factors
    )))
}

fn format_text(s: &str) -> Result<Out<f64>, Error> {
    let v = common::ints(s).map_err(|_| bad_fixture())?;
    let mut d = Dimension::DIMENSIONLESS;
    for (slot, &e) in d.exponents.iter_mut().zip(&v) {
        *slot = i32::try_from(e).map_err(|_| bad_fixture())?;
    }
    let mut buf = vec![0_u8; index_at(&v, 7)?];
    format_dimension(d, &mut buf).map(|t| Out::Text(t.to_string()))
}

fn basis_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s).map_err(|_| bad_fixture())?;
    let mut out = vec![[0_i64; MAX_VARIABLES]; index_at(&rest, 0)?];
    let k = nullspace_basis(&vars, &mut out)?;
    let mut items = vec![i64::try_from(k).map_err(|_| bad_fixture())?];
    for row in out.iter().take(k) {
        items.extend(row.iter().take(vars.len()).copied());
    }
    Ok(Out::Text(common::join(&items)))
}

fn repeating_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s).map_err(|_| bad_fixture())?;
    let mut out = vec![0_usize; index_at(&rest, 0)?];
    let r = default_repeating(&vars, &mut out)?;
    let mut items = vec![r];
    items.extend(out.iter().take(r).copied());
    Ok(Out::Text(common::join(&items)))
}

fn groups_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s).map_err(|_| bad_fixture())?;
    let count = index_at(&rest, 0)?;
    let repeating = rest
        .get(1..1 + count)
        .ok_or_else(bad_fixture)?
        .iter()
        .map(|&index| usize::try_from(index).map_err(|_| bad_fixture()))
        .collect::<Result<Vec<_>, _>>()?;
    let len = usize::try_from(*rest.last().ok_or_else(bad_fixture)?).map_err(|_| bad_fixture())?;
    let mut out = vec![[Fraction::ZERO; MAX_VARIABLES]; len];
    let k = pi_groups(&vars, &repeating, &mut out)?;
    let mut items = vec![Fraction::from_int(
        i128::try_from(k).map_err(|_| bad_fixture())?,
    )];
    for row in out.iter().take(k) {
        items.extend(row.iter().take(vars.len()).copied());
    }
    Ok(Out::Text(common::join(&items)))
}

fn similarity_value<T: Float>(s: &str, group_only: bool) -> Result<Out<T>, Error> {
    let mut args = s.split(',');
    let mut next = || args.next().ok_or_else(bad_fixture);
    let n: usize = next()?.parse().map_err(|_| bad_fixture())?;
    let mut group = Vec::new();
    for _ in 0..n {
        // The fixture holds the numerator of a half-step exponent.
        let numerator: i64 = next()?.parse().map_err(|_| bad_fixture())?;
        group.push(Fraction::new(i128::from(numerator), 2).ok_or_else(bad_fixture)?);
    }
    let mut floats = |count: usize| -> Result<Vec<T>, Error> {
        (0..count)
            .map(|_| {
                let v: f64 = next()?.parse().map_err(|_| bad_fixture())?;
                Ok(T::from_f64(v))
            })
            .collect()
    };
    let model = floats(n)?;
    if group_only {
        return pi_value(&group, &model).map(Out::Value);
    }
    let prototype = floats(n)?;
    let unknown: usize = next()?.parse().map_err(|_| bad_fixture())?;
    prototype_value(&group, &model, &prototype, unknown).map(Out::Value)
}

fn repeating_preference_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s).map_err(|_| bad_fixture())?;
    let (len, order) = rest.split_last().ok_or_else(bad_fixture)?;
    let order = order
        .iter()
        .map(|&i| usize::try_from(i).map_err(|_| bad_fixture()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = vec![usize::MAX; usize::try_from(*len).map_err(|_| bad_fixture())?];
    let r = repeating_by_preference(&vars, &order, &mut out)?;
    let mut items = vec![r];
    items.extend(out.iter().take(r).copied());
    Ok(Out::Text(common::join(&items)))
}

fn is_repeating_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s).map_err(|_| bad_fixture())?;
    let set = rest
        .get(1..)
        .ok_or_else(bad_fixture)?
        .iter()
        .map(|&i| usize::try_from(i).map_err(|_| bad_fixture()))
        .collect::<Result<Vec<_>, _>>()?;
    is_repeating_set(&vars, &set).map(|v| Out::Text(usize::from(v).to_string()))
}

fn similarity_entries(entries: &mut Vec<Entry>) -> io::Result<()> {
    for (name, kind, report) in [
        (
            "pi_value",
            "f64",
            common::replay_data::<f64, _>("similarity.tsv", false, "pi_value", |_, s| {
                similarity_value(s, true)
            })?,
        ),
        (
            "pi_value",
            "f32",
            common::replay_data::<f32, _>("similarity_f32.tsv", false, "pi_value", |_, s| {
                similarity_value(s, true)
            })?,
        ),
        (
            "prototype_value",
            "f64",
            common::replay_data::<f64, _>("similarity.tsv", false, "prototype_value", |_, s| {
                similarity_value(s, false)
            })?,
        ),
        (
            "prototype_value",
            "f32",
            common::replay_data::<f32, _>(
                "similarity_f32.tsv",
                false,
                "prototype_value",
                |_, s| similarity_value(s, false),
            )?,
        ),
    ] {
        entries.push(Entry { name, kind, report });
    }
    Ok(())
}

fn more_entries(entries: &mut Vec<Entry>) -> io::Result<()> {
    macro_rules! float_in {
        ($name:ident, $func:path, $file:literal, [$($arg:ident),+]) => {
            entries.push(Entry { name: stringify!($name), kind: "f64",
                report: common::replay_data::<f64, _>(concat!($file, ".tsv"), false, stringify!($name), |a, _| {
                    let [$($arg),+] = a.try_into().map_err(|_| bad_fixture())?;
                    $func($($arg),+).map(Out::Value)
                })? });
            entries.push(Entry { name: stringify!($name), kind: "f32",
                report: common::replay_data::<f32, _>(concat!($file, "_f32.tsv"), false, stringify!($name), |a, _| {
                    let [$($arg),+] = a.try_into().map_err(|_| bad_fixture())?;
                    $func($($arg),+).map(Out::Value)
                })? });
        };
    }
    macro_rules! exact_in {
        ($name:ident, $body:expr) => {
            entries.push(Entry {
                name: stringify!($name),
                kind: "exact",
                report: common::replay_data::<f64, _>(
                    "repeating.tsv",
                    true,
                    stringify!($name),
                    |_, s| $body(s),
                )?,
            });
        };
    }
    float_in!(archimedes, forces::archimedes, "forces2", [a, b, c, d, e]);
    float_in!(galilei, forces::galilei, "forces2", [a, b, c]);
    float_in!(morton, forces::morton, "forces2", [a, b, c, d, e]);
    float_in!(ohnesorge, forces::ohnesorge, "forces2", [a, b, c, d]);
    float_in!(dean, forces::dean, "forces2", [a, b, c, d, e]);
    float_in!(rossby, forces::rossby, "forces3", [a, b, c]);
    float_in!(ekman, forces::ekman, "forces3", [a, b, c]);
    float_in!(cauchy, forces::cauchy, "forces3", [a, b, c]);
    float_in!(stokes_number, forces::stokes_number, "forces3", [a, b, c]);
    float_in!(hartmann, forces::hartmann, "forces3", [a, b, c, d]);
    float_in!(jakob, heat::jakob, "heat2", [a, b, c]);
    float_in!(stefan, heat::stefan, "heat2", [a, b, c]);
    float_in!(graetz, heat::graetz, "heat2", [a, b, c, d]);
    float_in!(boiling, heat::boiling, "heat2", [a, b, c]);
    float_in!(damkohler, mass::damkohler, "mass2", [a, b, c]);
    float_in!(thiele_modulus, mass::thiele_modulus, "mass2", [a, b, c]);
    float_in!(mass_stanton, mass::mass_stanton, "mass2", [a, b]);
    float_in!(mass_biot, mass::mass_biot, "mass2", [a, b, c]);
    similarity_entries(entries)?;
    exact_in!(repeating_by_preference, repeating_preference_text);
    exact_in!(is_repeating_set, is_repeating_text);
    Ok(())
}

fn entries() -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    macro_rules! exact {
        ($name:ident, $body:expr) => {
            entries.push(Entry {
                name: stringify!($name),
                kind: "exact",
                report: common::replay::<f64, _>(stringify!($name), |_, s| $body(s))?,
            });
        };
    }
    macro_rules! float {
        ($name:ident, [$($arg:ident),+]) => {
            entries.push(Entry { name: stringify!($name), kind: "f64",
                report: common::replay::<f64, _>(stringify!($name), |a, _| {
                    let [$($arg),+] = a.try_into().map_err(|_| bad_fixture())?;
                    $name($($arg),+).map(Out::Value)
                })? });
            entries.push(Entry { name: stringify!($name), kind: "f32",
                report: common::replay::<f32, _>(stringify!($name), |a, _| {
                    let [$($arg),+] = a.try_into().map_err(|_| bad_fixture())?;
                    $name($($arg),+).map(Out::Value)
                })? });
        };
    }
    // Module order follows src/lib.rs; each float function has f64 before f32.
    exact!(catalog, catalog_text);
    exact!(find, |s| find(s).map(|n| Out::Text(n.function.to_string())));
    float!(grashof, [a, b, c, d, e]);
    float!(rayleigh, [a, b, c, d, e, f]);
    float!(richardson, [a, b, c, d, e]);
    float!(eckert, [a, b, c]);
    float!(reynolds, [a, b, c, d]);
    float!(reynolds_kinematic, [a, b, c]);
    float!(mach, [a, b]);
    float!(froude, [a, b, c]);
    float!(euler, [a, b, c]);
    float!(strouhal, [a, b, c]);
    float!(knudsen, [a, b]);
    float!(weber, [a, b, c, d]);
    float!(capillary, [a, b, c]);
    float!(bond, [a, b, c, d]);
    float!(prandtl, [a, b, c]);
    float!(nusselt, [a, b, c]);
    float!(biot, [a, b, c]);
    float!(peclet, [a, b, c]);
    float!(stanton, [a, b, c, d]);
    float!(fourier, [a, b, c]);
    float!(schmidt, [a, b]);
    float!(sherwood, [a, b, c]);
    float!(lewis, [a, b]);
    float!(mass_peclet, [a, b, c]);
    exact!(rank, |s| rank(
        &common::variables(s).map_err(|_| bad_fixture())?.0
    )
    .map(|r| Out::Text(r.to_string())));
    exact!(product_dimension, |s| {
        let (vars, exponents) = common::variables(s).map_err(|_| bad_fixture())?;
        product_dimension(&vars, &exponents).map(|d| Out::Text(common::join(&d.exponents)))
    });
    exact!(format_dimension, format_text);
    exact!(parse_dimension, |s| parse_dimension(s)
        .map(|d| Out::Text(common::join(&d.exponents))));
    exact!(nullspace_basis, basis_text);
    exact!(default_repeating, repeating_text);
    exact!(pi_groups, groups_text);
    more_entries(&mut entries)?;
    Ok(entries)
}

fn write_report(mut out: impl Write, entries: &[Entry]) -> io::Result<()> {
    writeln!(out, "[")?;
    for (index, entry) in entries.iter().enumerate() {
        let Entry { name, kind, report } = entry;
        let comma = if index + 1 == entries.len() { "" } else { "," };
        writeln!(
            out,
            "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}{comma}",
            report.rows, report.error_rows, report.x_rows, report.worst
        )?;
    }
    writeln!(out, "]")
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected an output path")?;
    let entries = entries()?;
    let mut out = io::BufWriter::new(std::fs::File::create(path)?);
    write_report(&mut out, &entries)?;
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given all functions, when fixtures replay, then each required type has one entry.
    #[test]
    fn covers_all_functions_and_types() -> io::Result<()> {
        let entries = entries()?;
        assert_eq!(entries.len(), 99);
        for name in catalog()
            .iter()
            .map(|n| n.function)
            .chain(["reynolds_kinematic"])
        {
            for kind in ["f64", "f32"] {
                assert_eq!(
                    entries
                        .iter()
                        .filter(|e| e.name == name && e.kind == kind)
                        .count(),
                    1
                );
            }
        }
        for name in [
            "catalog",
            "find",
            "rank",
            "product_dimension",
            "format_dimension",
            "parse_dimension",
            "nullspace_basis",
            "default_repeating",
            "pi_groups",
        ] {
            let matches: Vec<_> = entries.iter().filter(|e| e.name == name).collect();
            assert_eq!(matches.len(), 1);
            assert!(
                matches
                    .iter()
                    .all(|e| e.kind == "exact" && e.report.worst == 0.0)
            );
        }
        assert!(entries.iter().all(|e| e.report.rows > 0));
        Ok(())
    }

    /// Given unchanged fixtures, when rendered twice, then bytes match the committed report.
    #[test]
    fn output_is_deterministic_and_matches_committed_report() -> io::Result<()> {
        let mut first = Vec::new();
        let mut second = Vec::new();
        write_report(&mut first, &entries()?)?;
        write_report(&mut second, &entries()?)?;
        assert_eq!(first, second);
        assert_eq!(first, include_bytes!("../docs/validation-report.json"));
        Ok(())
    }
}
