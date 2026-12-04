//! Replays every fixture row through `call` of the module crate on the native build and prints
//! the results as bits, for the check under Node (`wasm/tests/replay.mjs`) and for the other
//! language replays.
//!
//! One `R` line for each row, with tab-separated fields: `R`, type (`f64` or `f32`), function,
//! case (`file:row`), arguments as 16 hex digits each (`-` for none), results as 16 hex digits
//! each (`-` for none), status, detail field (`-` for none). A `U` line gives a function that no
//! row reaches. The last line is `END <count>` with the number of `R` lines.
//! A row that the module cannot give the buffer capacity of (the column error `out`) is called,
//! but its column error is not checked: the module has a fixed capacity.
use core::fmt::Write as _;
use std::io::Write as _;

use ricemath_dimensional_wasm::{FUNCTION_NAMES, Fault, call};

/// A fixture file: label, text, `f32` rounding, exact layout.
type Source = (&'static str, &'static str, bool, bool);

/// Every fixture file of the repository.
const SOURCES: [Source; 14] = [
    (
        "exact",
        include_str!("../../tests/fixtures/exact.tsv"),
        false,
        true,
    ),
    (
        "values",
        include_str!("../../tests/fixtures/values.tsv"),
        false,
        false,
    ),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        true,
        false,
    ),
    (
        "forces2",
        include_str!("../../tests/data/forces2.tsv"),
        false,
        false,
    ),
    (
        "forces2_f32",
        include_str!("../../tests/data/forces2_f32.tsv"),
        true,
        false,
    ),
    (
        "forces3",
        include_str!("../../tests/data/forces3.tsv"),
        false,
        false,
    ),
    (
        "forces3_f32",
        include_str!("../../tests/data/forces3_f32.tsv"),
        true,
        false,
    ),
    (
        "heat2",
        include_str!("../../tests/data/heat2.tsv"),
        false,
        false,
    ),
    (
        "heat2_f32",
        include_str!("../../tests/data/heat2_f32.tsv"),
        true,
        false,
    ),
    (
        "mass2",
        include_str!("../../tests/data/mass2.tsv"),
        false,
        false,
    ),
    (
        "mass2_f32",
        include_str!("../../tests/data/mass2_f32.tsv"),
        true,
        false,
    ),
    (
        "repeating",
        include_str!("../../tests/data/repeating.tsv"),
        false,
        true,
    ),
    (
        "similarity",
        include_str!("../../tests/data/similarity.tsv"),
        false,
        false,
    ),
    (
        "similarity_f32",
        include_str!("../../tests/data/similarity_f32.tsv"),
        true,
        false,
    ),
];

/// The argument values of a text row: bytes of a text, or integers.
fn exact_args(name: &str, text: &str) -> Result<Vec<f64>, String> {
    if name == "catalog" {
        return Ok(Vec::new());
    }
    if name == "parse_dimension" || name == "find" {
        return Ok(text.bytes().map(f64::from).collect());
    }
    let v = text
        .split(',')
        .map(|s| s.parse::<f64>().map_err(|e| format!("{text}: {e}")))
        .collect::<Result<Vec<_>, _>>()?;
    let (head, rest): (&[f64], &[f64]) = if name == "format_dimension" {
        (&v, &[])
    } else {
        let first = text.split(',').next().unwrap_or_default();
        let n = first.parse::<usize>().map_err(|e| format!("{text}: {e}"))?;
        v.split_at_checked(7 * n + 1)
            .ok_or_else(|| format!("{text}: too short"))?
    };
    let inner = |from: usize, cut: usize| rest.get(from..rest.len().saturating_sub(cut));
    let no_count = head.get(1..).unwrap_or_default();
    let (first, tail) = match name {
        "pi_groups" => (head, inner(1, 1)),
        "repeating_by_preference" => (head, inner(0, 1)),
        "is_repeating_set" => (head, inner(1, 0)),
        "product_dimension" | "format_dimension" => (head, Some(rest)),
        _ => (no_count, Some(&[][..])),
    };
    let tail = tail.ok_or_else(|| format!("{text}: bad tail"))?;
    Ok([first, tail].concat())
}

/// The module layout of a similarity row `[n, n numerators of halves, ...]`: `[n, (numerator,
/// 2) for each, ...]`.
fn halves(row: &[f64]) -> Vec<f64> {
    let n = row.first().map_or(0, |x| {
        (0..=17)
            .find(|k| f64::from(*k).to_bits() == x.to_bits())
            .unwrap_or(0)
    });
    let (group, rest) = row.get(1..).unwrap_or_default().split_at(
        usize::try_from(n)
            .unwrap_or(0)
            .min(row.len().saturating_sub(1)),
    );
    let mut out = vec![f64::from(n)];
    for g in group {
        out.extend([*g, 2.0]);
    }
    out.extend(rest);
    out
}

/// The 16 hex digits of the bits of each value, comma-separated; `-` for none.
fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect();
    parts.join(",")
}

/// The detail field of a core fault as text.
fn field_text(field: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| {
            let [b] = c.to_ne_bytes();
            b
        })
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Checks the status of a row against its error column.
fn check_error(case: &str, column: &str, status: i32, field: &str) -> Result<(), String> {
    let want = match column {
        "-" => (0, String::new()),
        "NoValue" => (2, String::new()),
        c if c.ends_with(":out") => return Ok(()),
        c => match c.strip_prefix("InvalidInput:") {
            Some(name) => (1, name.to_string()),
            None => return Err(format!("{case}: unknown error column {c:?}")),
        },
    };
    if (status & 255, field) == (want.0, want.1.as_str()) {
        Ok(())
    } else {
        Err(format!(
            "{case}: column {column:?}, got status {status} field {field:?}"
        ))
    }
}

/// Calls one row and appends its `R` line.
fn row(
    src: &Source,
    line: &str,
    number: usize,
    seen: &mut [bool],
    out: &mut String,
) -> Result<(), String> {
    let (label, _, single, exact) = *src;
    let case = format!("{label}:{number}");
    let f: Vec<&str> = line.split('\t').collect();
    let name = f.first().copied().ok_or_else(|| format!("{case}: empty"))?;
    let (text, column) = (
        f.get(1).copied().unwrap_or(""),
        f.get(2).copied().unwrap_or("-"),
    );
    let args = if exact {
        exact_args(name, text).map_err(|e| format!("{case}: {e}"))?
    } else {
        text.split(',')
            .map(|s| s.parse::<f64>().map_err(|e| format!("{case}: {s}: {e}")))
            .collect::<Result<Vec<_>, _>>()?
    };
    let args = if name == "pi_value" || name == "prototype_value" {
        halves(&args)
    } else {
        args
    };
    let function = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())
        .ok_or_else(|| format!("{case}: unknown function {name}"))?;
    let slot = seen.get_mut(function).ok_or("function number")?;
    *slot = true;
    let mut results = Vec::new();
    let id = u32::try_from(function).map_err(|e| e.to_string())?;
    let done = if single {
        call::<f32>(id, &args, &mut results)
    } else {
        call::<f64>(id, &args, &mut results)
    };
    let (status, field) = match done {
        Ok(()) => (0, String::new()),
        Err(Fault::BadCall(reason)) => return Err(format!("{case}: bad call: {reason}")),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            (d.code, field_text(&d.field))
        }
    };
    check_error(&case, column, status, &field)?;
    let ty = if single { "f32" } else { "f64" };
    let shown = if field.is_empty() {
        "-"
    } else {
        field.as_str()
    };
    let (a, r) = (hex(&args), hex(&results));
    writeln!(out, "R\t{ty}\t{name}\t{case}\t{a}\t{r}\t{status}\t{shown}").map_err(|e| e.to_string())
}

/// Extra binding checks use B lines so existing fixture-only consumers retain their R count.
fn binding_rows(out: &mut String) -> Result<(), String> {
    use ricemath_dimensional::{Dimension, Echelon, Rational};
    let d = Dimension::LENGTH;
    for (name, args, result) in [
        (
            "dimension_product",
            [d.exponents.as_slice(), d.exponents.as_slice()].concat(),
            d.product(d),
        ),
        (
            "dimension_quotient",
            [d.exponents.as_slice(), d.exponents.as_slice()].concat(),
            d.quotient(d),
        ),
        (
            "dimension_power",
            [d.exponents.as_slice(), &[2]].concat(),
            d.power(2),
        ),
    ] {
        let args = args.into_iter().map(f64::from).collect::<Vec<_>>();
        let values = result.map_err(|e| e.to_string())?.exponents.map(f64::from);
        writeln!(
            out,
            "B\tf64\t{name}\tbinding:1\t{}\t{}\t0\t-",
            hex(&args),
            hex(&values)
        )
        .map_err(|e| e.to_string())?;
    }
    let a = Rational::new(2, 3).map_err(|e| e.to_string())?;
    let b = Rational::new(3, 4).map_err(|e| e.to_string())?;
    for (name, args, result) in [
        ("rational_new", vec![2.0, 3.0], Rational::new(2, 3)),
        ("rational_checked_neg", vec![2.0, 3.0], a.checked_neg()),
        (
            "rational_checked_add",
            vec![2.0, 3.0, 3.0, 4.0],
            a.checked_add(b),
        ),
        (
            "rational_checked_sub",
            vec![2.0, 3.0, 3.0, 4.0],
            a.checked_sub(b),
        ),
        (
            "rational_checked_mul",
            vec![2.0, 3.0, 3.0, 4.0],
            a.checked_mul(b),
        ),
        (
            "rational_checked_div",
            vec![2.0, 3.0, 3.0, 4.0],
            a.checked_div(b),
        ),
    ] {
        let q = result.map_err(|e| e.to_string())?;
        let values = [q.numer(), q.denom()].map(|v| i32::try_from(v).map(f64::from));
        let values = values
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        writeln!(
            out,
            "B\tf64\t{name}\tbinding:1\t{}\t{}\t0\t-",
            hex(&args),
            hex(&values)
        )
        .map_err(|e| e.to_string())?;
    }
    let error = Echelon::new(&[])
        .err()
        .ok_or("expected empty matrix error")?;
    let detail = ricemath_dimensional_capi::fault_of(&error, &["vars"]).detail();
    writeln!(
        out,
        "B\tf64\techelon_form\tbinding:1\t-\t-\t{}\tvars",
        detail.code
    )
    .map_err(|e| e.to_string())
}

/// Replays every file; the output text and the row count.
fn replay() -> Result<(String, usize), String> {
    let mut out = String::new();
    let mut seen = [false; FUNCTION_NAMES.len()];
    let mut count = 0;
    for src in &SOURCES {
        let rows = src.1.lines().filter(|l| !l.starts_with('#')).skip(1);
        for (i, line) in rows.enumerate() {
            row(src, line, i + 1, &mut seen, &mut out)?;
            count += 1;
        }
    }
    for (name, hit) in FUNCTION_NAMES.iter().zip(seen) {
        if !hit {
            writeln!(out, "U\t{}", name.to_string_lossy()).map_err(|e| e.to_string())?;
        }
    }
    binding_rows(&mut out)?;
    Ok((out, count))
}

fn main() -> Result<(), String> {
    let (text, count) = replay()?;
    let mut stdout = std::io::stdout().lock();
    write!(stdout, "{text}")
        .and_then(|()| writeln!(stdout, "END {count}"))
        .map_err(|e| e.to_string())
}
