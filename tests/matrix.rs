//! Tests of the dimension matrix: the replay of every fixture row of `rank` and
//! `product_dimension` (routes O and X), and the properties of route P.

mod common;

use common::Out;
use ricemath_dimensional::matrix::{Echelon, product_dimension, rank};
use ricemath_dimensional::{Dimension, Error};

fn rank_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, _) = common::variables(s);
    rank(&vars).map(|r| Out::Text(r.to_string()))
}

fn product_text(s: &str) -> Result<Out<f64>, Error> {
    let (vars, exponents) = common::variables(s);
    product_dimension(&vars, &exponents).map(|d| Out::Text(common::join(&d.exponents)))
}

#[test]
fn rank_replays() {
    let r = common::replay::<f64, _>("rank", |_, s| rank_text(s));
    assert_eq!(r.counts(), (26, 4, 22));
}

#[test]
fn product_dimension_replays() {
    let r = common::replay::<f64, _>("product_dimension", |_, s| product_text(s));
    assert_eq!(r.counts(), (89, 26, 42));
}

/// Route P: the rank is at most `min(7, n)` and a permutation of the variables keeps it.
#[test]
fn rank_properties() {
    let vars = [
        Dimension::HEAT_TRANSFER_COEFFICIENT,
        Dimension::LENGTH,
        Dimension::THERMAL_CONDUCTIVITY,
        Dimension::SPEED,
        Dimension::DENSITY,
        Dimension::DYNAMIC_VISCOSITY,
        Dimension::SPECIFIC_HEAT,
    ];
    assert_eq!(rank(&vars), Ok(4));
    let mut turned = vars;
    turned.rotate_left(3);
    assert_eq!(rank(&turned), Ok(4));
    turned.reverse();
    assert_eq!(rank(&turned), Ok(4));
    let e = Echelon::new(&vars).unwrap();
    assert_eq!(e.pivots(), &[0, 1, 3, 4]); // k = h l in dimensions
    assert_eq!(e.variables(), 7);
}

/// Route P: the named groups of forced convection are dimensionless (Nusselt, Reynolds,
/// Prandtl over the variables h, l, k, v, rho, mu, cp).
#[test]
fn named_groups_are_dimensionless() {
    let vars = [
        Dimension::HEAT_TRANSFER_COEFFICIENT,
        Dimension::LENGTH,
        Dimension::THERMAL_CONDUCTIVITY,
        Dimension::SPEED,
        Dimension::DENSITY,
        Dimension::DYNAMIC_VISCOSITY,
        Dimension::SPECIFIC_HEAT,
    ];
    for exponents in [
        [1, 1, -1, 0, 0, 0, 0],
        [0, 1, 0, 1, 1, -1, 0],
        [0, 0, -1, 0, 0, 1, 1],
    ] {
        assert_eq!(
            product_dimension(&vars, &exponents),
            Ok(Dimension::DIMENSIONLESS)
        );
    }
    assert_eq!(
        product_dimension(&vars, &[1, 0, 0, 0, 0, 0, 0]),
        Ok(Dimension::HEAT_TRANSFER_COEFFICIENT)
    );
}
