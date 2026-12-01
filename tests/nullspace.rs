//! Tests of the integer nullspace: the replay of every fixture row of `nullspace_basis`
//! (routes O and X), and the properties of route P.

mod common;

use common::Out;
use ricemath_dimensional::matrix::{Echelon, MAX_VARIABLES, product_dimension, rank};
use ricemath_dimensional::nullspace::nullspace_basis;
use ricemath_dimensional::{Dimension, Error};

fn basis_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s);
    let len = usize::try_from(rest[0]).unwrap();
    let n = vars.len();
    let mut out = vec![[0_i64; MAX_VARIABLES]; len];
    nullspace_basis(&vars, &mut out).map(|k| {
        let mut text = Vec::new();
        text.push(i64::try_from(k).unwrap());
        for row in out.iter().take(k) {
            text.extend(row.iter().take(n).copied());
        }
        Out::Text(common::join(&text))
    })
}

#[test]
fn nullspace_basis_replays() {
    let report = common::replay::<f64, _>("nullspace_basis", |_, s| basis_text(s));
    assert_eq!(report.counts(), (64, 24, 40));
}

/// The positive greatest common divisor of `entries` (0 when every entry is 0).
fn positive_gcd(entries: &[i64]) -> u64 {
    entries.iter().fold(0_u64, |mut acc, &entry| {
        let mut other = entry.unsigned_abs();
        while other != 0 {
            let remainder = acc % other;
            acc = other;
            other = remainder;
        }
        acc
    })
}

/// Route P: each value row is `n - rank` primitive dimensionless vectors, free entry positive.
#[test]
fn groups_are_dimensionless_and_primitive() {
    for row in common::exact_rows() {
        if row.function != "nullspace_basis" || row.error.is_some() {
            continue;
        }
        let (vars, rest) = common::variables(&row.text);
        let len = usize::try_from(rest[0]).unwrap();
        let n = vars.len();
        let mut out = vec![[7_i64; MAX_VARIABLES]; len + 1];
        let k = nullspace_basis(&vars, &mut out).unwrap();
        assert_eq!(k, n - rank(&vars).unwrap());
        let echelon = Echelon::new(&vars).unwrap();
        let free: Vec<usize> = (0..n)
            .filter(|column| !echelon.pivots().contains(column))
            .collect();
        assert_eq!(free.len(), k);
        for (group, &column) in free.iter().enumerate() {
            let vector: Vec<i64> = out
                .get(group)
                .map(|exponents| exponents.iter().take(n).copied().collect())
                .unwrap_or_default();
            assert_eq!(
                product_dimension(&vars, &vector),
                Ok(Dimension::DIMENSIONLESS)
            );
            assert_eq!(positive_gcd(&vector), 1);
            let row_out = out.get(group).unwrap();
            assert!(row_out.get(column).copied().unwrap_or(0) > 0);
            for &other in &free {
                if other != column {
                    assert_eq!(row_out.get(other).copied().unwrap_or(1), 0);
                }
            }
            assert!(row_out.iter().skip(n).all(|&entry| entry == 0));
        }
        assert!(
            out.iter()
                .skip(k)
                .all(|tail| tail.iter().all(|&entry| entry == 7))
        );
    }
}

/// Route P: the pipe-flow problem of the crate doc (7 variables, rank 3) gives 4 vectors,
/// and rows from `k` on stay at the fill value 7.
#[test]
fn pipe_flow_has_four_groups_and_leaves_the_tail() {
    let vars = [
        Dimension::PRESSURE,
        Dimension::LENGTH,
        Dimension::LENGTH,
        Dimension::DENSITY,
        Dimension::DYNAMIC_VISCOSITY,
        Dimension::SPEED,
        Dimension::LENGTH,
    ];
    assert_eq!(rank(&vars), Ok(3));
    let mut out = [[7_i64; MAX_VARIABLES]; 8];
    assert_eq!(nullspace_basis(&vars, &mut out), Ok(4));
    assert!(
        out.iter()
            .skip(4)
            .all(|row| row.iter().all(|&entry| entry == 7))
    );
}
