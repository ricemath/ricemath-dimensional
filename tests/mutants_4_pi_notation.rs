//! Boundary checks for the fourth mutation group (pi, notation, rational).
//!
//! The eight mutants of this group are equivalent through the public API; see
//! `docs/mutants/4-pi-notation.md`. These tests pin the boundaries that the
//! equivalence argument depends on: half-integer exponents, the unknown of either
//! sign, exponent `-1` and `+1` in notation, and negative input denominators.

use ricemath_dimensional::notation::{format_dimension, parse_dimension};
use ricemath_dimensional::pi::{pi_value, prototype_value};
use ricemath_dimensional::{Dimension, Error, Fraction};

fn half(numerator: i128) -> Fraction {
    Fraction::new(numerator, 2).unwrap()
}

#[test]
fn half_integer_exponents_give_exact_square_roots() {
    // 16^(1/2) = 4 and 16^(-1/2) = 1/4, exact in both float types.
    assert_eq!(pi_value(&[half(1)], &[16.0_f64]), Ok(4.0));
    assert_eq!(pi_value(&[half(-1)], &[16.0_f64]), Ok(0.25));
    assert_eq!(pi_value(&[half(1)], &[16.0_f32]), Ok(4.0));
    // 2 * 16^(-1/2) * 64^(1/2) = 2 * 8 / 4 = 4.
    assert_eq!(
        pi_value(&[Fraction::ONE, half(-1), half(1)], &[2.0_f64, 16.0, 64.0]),
        Ok(4.0)
    );
}

#[test]
fn prototype_with_half_integer_known_exponents_and_either_unknown_sign() {
    // pi = x * y^(-1/2): model 2 * 16^(-1/2) = 1/2, so x = 1/2 * 64^(1/2) = 4.
    let group = [Fraction::ONE, half(-1)];
    assert_eq!(
        prototype_value(&group, &[2.0_f64, 16.0], &[1.0, 64.0], 0),
        Ok(4.0)
    );
    // pi = x^-1 * y^(1/2): model 16^(1/2) / 2 = 2, so x = 64^(1/2) / 2 = 4.
    let group = [Fraction::from_int(-1), half(1)];
    assert_eq!(
        prototype_value(&group, &[2.0_f64, 16.0], &[1.0, 64.0], 0),
        Ok(4.0)
    );
    assert_eq!(
        prototype_value(&group, &[2.0_f32, 16.0], &[1.0, 64.0], 0),
        Ok(4.0)
    );
}

#[test]
fn unit_exponents_of_either_sign_in_notation() {
    let mut buffer = [0; 32];
    let dimension = Dimension {
        exponents: [1, -1, 0, 0, 0, 0, -2],
    };
    assert_eq!(format_dimension(dimension, &mut buffer), Ok("M L^-1 J^-2"));
    assert_eq!(parse_dimension("M L^-1 J^-2"), Ok(dimension));
    assert_eq!(
        parse_dimension("M^"),
        Err(Error::InvalidInput {
            name: "text",
            reason: "must follow the dimension notation grammar",
        })
    );
}

#[test]
fn negative_denominators_move_their_sign_to_the_numerator() {
    let value = Fraction::new(6, -4).unwrap();
    assert_eq!((value.numer(), value.denom()), (-3, 2));
    let value = Fraction::new(-6, -4).unwrap();
    assert_eq!((value.numer(), value.denom()), (3, 2));
    let value = Fraction::new(1, -1).unwrap();
    assert_eq!((value.numer(), value.denom()), (-1, 1));
    // Division by a negative value reduces a negative intermediate denominator.
    let value = half(1).checked_div(Fraction::from_int(-3)).unwrap();
    assert_eq!((value.numer(), value.denom()), (-1, 6));
}
