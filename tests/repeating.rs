//! Exact replay and properties of preference-based repeating sets.
mod common;
use ricemath_dimensional::pi::{
    default_repeating, is_repeating_set, pi_groups, repeating_by_preference,
};
use ricemath_dimensional::{Dimension, Error, MAX_VARIABLES, Rational};

fn indices(values: &[i64]) -> Vec<usize> {
    values
        .iter()
        .map(|&v| usize::try_from(v).unwrap())
        .collect()
}

#[test]
fn repeating_replays_and_properties() {
    let data = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/repeating.tsv"
    ))
    .unwrap();
    let mut lines = data.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("function\targs\terror\tvalue\tx"));
    let mut counts = [0; 2];
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let (vars, rest) = common::variables(fields[1]);
        let result = if fields[0] == "repeating_by_preference" {
            counts[0] += 1;
            let order = indices(&rest[..rest.len() - 1]);
            let mut out = vec![usize::MAX; usize::try_from(*rest.last().unwrap()).unwrap()];
            repeating_by_preference(&vars, &order, &mut out).map(|r| {
                assert!(out[r..].iter().all(|&v| v == usize::MAX));
                assert_eq!(is_repeating_set(&vars, &out[..r]), Ok(true));
                let mut groups = [[Rational::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
                assert_eq!(pi_groups(&vars, &out[..r], &mut groups), Ok(vars.len() - r));
                let first = order.iter().find(|&&i| vars[i] != Dimension::DIMENSIONLESS);
                assert_eq!(out[..r].first(), first.copied().as_ref());
                let mut expected = [0; MAX_VARIABLES];
                if order.iter().copied().eq(0..vars.len()) {
                    assert_eq!(default_repeating(&vars, &mut expected), Ok(r));
                    assert_eq!(out[..r], expected[..r]);
                }
                let mut value = vec![r];
                value.extend_from_slice(&out[..r]);
                common::join(&value)
            })
        } else {
            assert_eq!(fields[0], "is_repeating_set");
            counts[1] += 1;
            assert_eq!(usize::try_from(rest[0]).unwrap(), rest.len() - 1);
            is_repeating_set(&vars, &indices(&rest[1..])).map(|v| usize::from(v).to_string())
        };
        if fields[2] == "-" {
            assert_eq!(result.as_deref(), Ok(fields[3]), "{line}");
            assert_eq!(fields[3], fields[4], "route X: {line}");
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. })
                if Some(name) == fields[2].strip_prefix("InvalidInput:")),
                "{line}"
            );
        }
    }
    assert!(counts.iter().all(|&n| n >= 20));
    let vars = [Dimension::LENGTH, Dimension::AREA, Dimension::TIME];
    assert_eq!(is_repeating_set(&vars, &[0, 1]), Ok(false));
}

#[test]
fn identity_matches_existing_fixtures() {
    let report = common::replay::<f64, _>("default_repeating", |_, s| {
        let (vars, rest) = common::variables(s);
        let mut out = vec![0; usize::try_from(rest[0]).unwrap()];
        let r = repeating_by_preference(&vars, &(0..vars.len()).collect::<Vec<_>>(), &mut out)?;
        let mut value = vec![r];
        value.extend_from_slice(&out[..r]);
        Ok(common::Out::Text(common::join(&value)))
    });
    assert_eq!(report.counts(), (44, 23, 21));
}
