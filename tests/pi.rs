//! Tests of the Buckingham pi groups: the replay of every fixture row of `default_repeating`
//! and `pi_groups` (routes O and X), and the properties of route P.

mod common;

use common::Out;
use ricemath_dimensional::pi::{default_repeating, pi_groups};
use ricemath_dimensional::{BASE_COUNT, Dimension, Error, MAX_VARIABLES, Fraction};

fn default_repeating_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s);
    let len = usize::try_from(rest[0]).unwrap();
    let mut out = vec![0_usize; len];
    let rank = default_repeating(&vars, &mut out)?;
    let mut text = vec![rank];
    text.extend_from_slice(&out[..rank]);
    Ok(Out::Text(common::join(&text)))
}

fn pi_groups_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, rest) = common::variables(s);
    let count = usize::try_from(rest[0]).unwrap();
    let repeating: Vec<usize> = rest
        .get(1..1 + count)
        .unwrap()
        .iter()
        .map(|&index| usize::try_from(index).unwrap())
        .collect();
    let len = usize::try_from(*rest.last().unwrap()).unwrap();
    let mut out = vec![[Fraction::ZERO; MAX_VARIABLES]; len];
    let groups = pi_groups(&vars, &repeating, &mut out)?;
    let mut items = vec![Fraction::from_int(i128::try_from(groups).unwrap())];
    for row in out.iter().take(groups) {
        items.extend(row.iter().take(vars.len()).copied());
    }
    Ok(Out::Text(common::join(&items)))
}

fn each_value(function: &str, mut body: impl FnMut(&str)) {
    for row in common::exact_rows() {
        if row.function == function && row.error.is_none() {
            body(&row.text);
        }
    }
}

/// The sum, in [`Fraction`], of exponent times the dimension exponent of one base quantity.
fn dimension_sum(vars: &[Dimension], row: &[Fraction], base: usize) -> Fraction {
    let mut sum = Fraction::ZERO;
    for (var, exponent) in vars.iter().zip(row) {
        let power = Fraction::from_int(i128::from(var.exponents[base]));
        sum = sum
            .checked_add(exponent.checked_mul(power).unwrap())
            .unwrap();
    }
    sum
}

#[test]
fn default_repeating_replays() {
    let report = common::replay::<f64, _>("default_repeating", |_, s| default_repeating_text(s));
    assert_eq!(report.counts(), (44, 23, 21));
}

#[test]
fn pi_groups_replays() {
    let report = common::replay::<f64, _>("pi_groups", |_, s| pi_groups_text(s));
    assert_eq!(report.counts(), (159, 88, 71));
}

/// Route P: every group of every value row is dimensionless, the free variable has exponent
/// 1, and every other entry of the row (including entries `n..16`) is 0. Rows past `k` stay
/// as the caller left them.
#[test]
fn groups_are_dimensionless() {
    let sentinel = Fraction::from_int(-7);
    each_value("pi_groups", |text| {
        let (vars, rest) = common::variables(text);
        let count = usize::try_from(rest[0]).unwrap();
        let repeating: Vec<usize> = rest
            .get(1..1 + count)
            .unwrap()
            .iter()
            .map(|&index| usize::try_from(index).unwrap())
            .collect();
        let mut out = vec![[sentinel; MAX_VARIABLES]; vars.len() + 1];
        let groups = pi_groups(&vars, &repeating, &mut out).unwrap();
        assert!(out[groups..].iter().flatten().all(|&e| e == sentinel));
        let mut free = Vec::new();
        for (index, _) in vars.iter().enumerate() {
            if !repeating.contains(&index) {
                free.push(index);
            }
        }
        assert_eq!(free.len(), groups);
        for (group, &variable) in free.iter().enumerate() {
            let row = &out[group];
            assert_eq!(row[variable], Fraction::ONE);
            for (index, exponent) in row.iter().enumerate() {
                let expected_one = index == variable;
                let repeating_entry = repeating.contains(&index);
                assert!(expected_one || repeating_entry || exponent.is_zero());
            }
            for base in 0..BASE_COUNT {
                assert!(dimension_sum(&vars, row, base).is_zero());
            }
        }
    });
}

/// Route P: the default repeating set of a value row is accepted and gives `n - rank` groups.
#[test]
fn default_repeating_is_accepted() {
    for function in ["default_repeating", "pi_groups"] {
        each_value(function, |text| {
            let (vars, _) = common::variables(text);
            let mut indices = vec![0_usize; vars.len()];
            let rank = default_repeating(&vars, &mut indices).unwrap();
            let mut out = vec![[Fraction::ZERO; MAX_VARIABLES]; vars.len()];
            let groups = pi_groups(&vars, &indices[..rank], &mut out).unwrap();
            assert_eq!(groups, vars.len() - rank);
        });
    }
}

/// Route P: length over the square root of area. Repeating area and time, the group of length
/// has exponent `-1/2` at area.
#[test]
fn length_has_half_exponent_on_area() {
    let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
    let mut out = [[Fraction::ZERO; MAX_VARIABLES]; 1];
    let groups = pi_groups(&vars, &[0, 2], &mut out).unwrap();
    assert_eq!(groups, 1);
    assert_eq!(out[0][0], Fraction::new(-1, 2).unwrap());
    assert_eq!(out[0][1], Fraction::ONE);
    assert_eq!(out[0][2], Fraction::ZERO);
}
