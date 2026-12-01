//! Replay all validation fixtures and write a deterministic JSON report to the first argument.

#[expect(
    dead_code,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::io::{self, Write};

use common::{Out, Report};
use ricemath_dimensional::{
    Dimension, Error, MAX_VARIABLES, Rational, biot, bond, capillary, catalog, default_repeating,
    eckert, euler, find, format_dimension, fourier, froude, grashof, knudsen, lewis, mach,
    mass_peclet, nullspace_basis, nusselt, parse_dimension, peclet, pi_groups, prandtl,
    product_dimension, rank, rayleigh, reynolds, reynolds_kinematic, richardson, schmidt, sherwood,
    stanton, strouhal, weber,
};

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
    let v = common::ints(s);
    let mut d = Dimension::DIMENSIONLESS;
    for (slot, &e) in d.exponents.iter_mut().zip(&v) {
        *slot = i32::try_from(e).map_err(|_| bad_fixture())?;
    }
    let mut buf = vec![0_u8; index_at(&v, 7)?];
    format_dimension(d, &mut buf).map(|t| Out::Text(t.to_string()))
}

fn basis_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s);
    let mut out = vec![[0_i64; MAX_VARIABLES]; index_at(&rest, 0)?];
    let k = nullspace_basis(&vars, &mut out)?;
    let mut items = vec![i64::try_from(k).map_err(|_| bad_fixture())?];
    for row in out.iter().take(k) {
        items.extend(row.iter().take(vars.len()).copied());
    }
    Ok(Out::Text(common::join(&items)))
}

fn repeating_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s);
    let mut out = vec![0_usize; index_at(&rest, 0)?];
    let r = default_repeating(&vars, &mut out)?;
    let mut items = vec![r];
    items.extend(out.iter().take(r).copied());
    Ok(Out::Text(common::join(&items)))
}

fn groups_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s);
    let count = index_at(&rest, 0)?;
    let repeating = rest
        .get(1..1 + count)
        .ok_or_else(bad_fixture)?
        .iter()
        .map(|&index| usize::try_from(index).map_err(|_| bad_fixture()))
        .collect::<Result<Vec<_>, _>>()?;
    let len = usize::try_from(*rest.last().ok_or_else(bad_fixture)?).map_err(|_| bad_fixture())?;
    let mut out = vec![[Rational::ZERO; MAX_VARIABLES]; len];
    let k = pi_groups(&vars, &repeating, &mut out)?;
    let mut items = vec![Rational::from_int(
        i64::try_from(k).map_err(|_| bad_fixture())?,
    )];
    for row in out.iter().take(k) {
        items.extend(row.iter().take(vars.len()).copied());
    }
    Ok(Out::Text(common::join(&items)))
}

fn entries() -> Vec<Entry> {
    let mut entries = Vec::new();
    macro_rules! exact {
        ($name:ident, $body:expr) => {
            entries.push(Entry {
                name: stringify!($name),
                kind: "exact",
                report: common::replay::<f64, _>(stringify!($name), |_, s| $body(s)),
            });
        };
    }
    macro_rules! float {
        ($name:ident, [$($arg:ident),+]) => {
            entries.push(Entry { name: stringify!($name), kind: "f64",
                report: common::replay::<f64, _>(stringify!($name), |a, _| {
                    let [$($arg),+] = a.try_into().map_err(|_| bad_fixture())?;
                    $name($($arg),+).map(Out::Value)
                }) });
            entries.push(Entry { name: stringify!($name), kind: "f32",
                report: common::replay::<f32, _>(stringify!($name), |a, _| {
                    let [$($arg),+] = a.try_into().map_err(|_| bad_fixture())?;
                    $name($($arg),+).map(Out::Value)
                }) });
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
    exact!(rank, |s| rank(&common::variables(s).0)
        .map(|r| Out::Text(r.to_string())));
    exact!(product_dimension, |s| {
        let (vars, exponents) = common::variables(s);
        product_dimension(&vars, &exponents).map(|d| Out::Text(common::join(&d.exponents)))
    });
    exact!(format_dimension, format_text);
    exact!(parse_dimension, |s| parse_dimension(s)
        .map(|d| Out::Text(common::join(&d.exponents))));
    exact!(nullspace_basis, basis_text);
    exact!(default_repeating, repeating_text);
    exact!(pi_groups, groups_text);
    entries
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
    let entries = entries();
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
    fn covers_all_functions_and_types() {
        let entries = entries();
        assert_eq!(entries.len(), 57);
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
    }

    /// Given unchanged fixtures, when rendered twice, then bytes match the committed report.
    #[test]
    fn output_is_deterministic_and_matches_committed_report() -> io::Result<()> {
        let mut first = Vec::new();
        let mut second = Vec::new();
        write_report(&mut first, &entries())?;
        write_report(&mut second, &entries())?;
        assert_eq!(first, second);
        assert_eq!(first, include_bytes!("../docs/validation-report.json"));
        Ok(())
    }
}
