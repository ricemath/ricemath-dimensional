//! Catalog replay tests (routes O and X) and dimensional and lookup properties (route P).
mod common;

use common::Out;
use ricemath_dimensional::catalog::{catalog, find};
use ricemath_dimensional::matrix::product_dimension;
use ricemath_dimensional::{Dimension, Error};

#[test]
fn catalog_replays() {
    let replay = common::replay::<f64, _>("catalog", |_, s| {
        let index = s.parse::<usize>().unwrap();
        let number = catalog().get(index).unwrap();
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
            number.symbol,
            number.name,
            number.function,
            number.definition,
            number.denominator,
            factors
        )))
    });
    assert_eq!(replay.counts(), (23, 0, 0));
}

#[test]
fn find_replays() {
    let replay = common::replay::<f64, _>("find", |_, s| {
        find(s).map(|number| Out::Text(number.function.to_string()))
    });
    assert_eq!(replay.counts(), (29, 6, 0));
}

/// Route P: all 23 symbols are distinct, and lookup returns each static entry.
#[test]
fn symbols_are_unique() {
    assert_eq!(catalog().len(), 23);
    let mut symbols = std::collections::BTreeSet::new();
    for number in catalog() {
        assert!(symbols.insert(number.symbol));
        assert!(core::ptr::eq(find(number.symbol).unwrap(), number));
    }
}

/// Route P: every defining product has zero dimension, including the square of Froude.
#[test]
fn entries_are_dimensionless() {
    for number in catalog() {
        let dimensions: Vec<_> = number.factors.iter().map(|f| f.dimension).collect();
        let exponents: Vec<_> = number
            .factors
            .iter()
            .map(|f| i64::from(f.exponent))
            .collect();
        assert_eq!(
            product_dimension(&dimensions, &exponents),
            Ok(Dimension::DIMENSIONLESS),
            "{}",
            number.symbol
        );
    }
    assert_eq!(find("Fr").unwrap().denominator, 2);
}

/// Route P: no defining product repeats a factor name.
#[test]
fn factor_names_are_distinct() {
    for number in catalog() {
        let mut names = std::collections::BTreeSet::new();
        for factor in number.factors {
            assert!(names.insert(factor.name), "{}", number.symbol);
        }
    }
}

/// Route P: symbols match exactly, with no case folding or trimming.
#[test]
fn lookup_is_exact() {
    assert_eq!(find("Re").unwrap().function, "reynolds");
    for symbol in ["re", "RE", " Re", "Re ", "", "unknown"] {
        assert!(matches!(
            find(symbol),
            Err(Error::InvalidInput { name: "symbol", .. })
        ));
    }
}
