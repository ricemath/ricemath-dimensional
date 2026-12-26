//! Boundary checks for the sixth mutation group (pi, notation, rational).
//!
//! The eight mutants that the tests did not catch are equivalent through the
//! public API; see `docs/mutants/6-pi-notation.md`. These tests pin the facts
//! that the equivalence argument uses, at the inputs next to each changed
//! operator: an exponent of -1 and of 1 in the notation, exponent text that
//! `parse_exponent` must refuse, a negative denominator in `Fraction::reduce`,
//! and a zero exponent next to non-zero ones in `pi_value`.
//! All reference values come from exact mathematics.

use ricemath_dimensional::notation::{format_dimension, parse_dimension};
use ricemath_dimensional::pi::{pi_value, prototype_value};
use ricemath_dimensional::{Dimension, Error, Fraction};

fn format(d: Dimension) -> Result<String, Error> {
    let mut buf = [0_u8; 64];
    format_dimension(d, &mut buf).map(str::to_owned)
}

#[test]
fn format_writes_a_minus_sign_only_for_negative_exponents() {
    // Exponent 0 is skipped, 1 has no `^`, -1 has `^-1`.
    assert_eq!(
        format(Dimension::new(0, 1, -1, 0, 0, 0, 0)).as_deref(),
        Ok("L T^-1")
    );
    assert_eq!(
        format(Dimension::new(-1, 0, 0, 0, 0, 0, 1)).as_deref(),
        Ok("M^-1 J")
    );
    assert_eq!(
        format(Dimension::new(2, 0, 0, 0, 0, 0, -2)).as_deref(),
        Ok("M^2 J^-2")
    );
    // The text reads back to the same dimension.
    let d = Dimension::new(-1, 1, 0, -3, 0, 0, 0);
    let text = format(d).unwrap();
    assert_eq!(parse_dimension(&text), Ok(d));
}

#[test]
fn parse_refuses_exponent_text_outside_the_grammar() {
    for text in [
        "L^", "L^+", "L^-", "L^+-1", "L^-+1", "L^--1", "L^1.5", "L^x", "L^ 1", "L^1e2",
    ] {
        assert!(parse_dimension(text).is_err(), "{text:?} must be refused");
    }
}

#[test]
fn parse_accepts_a_signed_exponent() {
    assert_eq!(
        parse_dimension("L^+2"),
        Ok(Dimension::new(0, 2, 0, 0, 0, 0, 0))
    );
    assert_eq!(
        parse_dimension("L^-2"),
        Ok(Dimension::new(0, -2, 0, 0, 0, 0, 0))
    );
    assert_eq!(parse_dimension("L^0"), Ok(Dimension::DIMENSIONLESS));
}

#[test]
fn reduce_moves_the_sign_to_the_numerator() {
    let a = Fraction::new(3, -6).unwrap();
    assert_eq!((a.numer(), a.denom()), (-1, 2));
    let b = Fraction::new(-3, -6).unwrap();
    assert_eq!((b.numer(), b.denom()), (1, 2));
    let c = Fraction::new(0, -5).unwrap();
    assert_eq!((c.numer(), c.denom()), (0, 1));
    let d = Fraction::new(5, -1).unwrap();
    assert_eq!((d.numer(), d.denom()), (-5, 1));
    assert!(Fraction::new(1, 0).is_none());
}

#[test]
fn pi_value_ignores_a_variable_with_exponent_zero() {
    // pi = a^1 * b^0 * c^-1 with a = 8, b = 3, c = 2: pi = 4 exactly.
    let group = [Fraction::ONE, Fraction::ZERO, Fraction::from_int(-1)];
    assert_eq!(pi_value(&group, &[8.0_f64, 3.0, 2.0]), Ok(4.0));
    // Half exponents: a^(1/2) with a = 16 and b^0: pi = 4 exactly.
    let half = Fraction::new(1, 2).unwrap();
    assert_eq!(pi_value(&[half, Fraction::ZERO], &[16.0_f64, 5.0]), Ok(4.0));
}

#[test]
fn prototype_value_with_a_zero_exponent_and_both_signs_of_the_unknown() {
    // pi = x * y^0 * z^-1. Model: x = 6, z = 3, so pi = 2. Prototype z = 5: x = 10.
    let group = [Fraction::ONE, Fraction::ZERO, Fraction::from_int(-1)];
    assert_eq!(
        prototype_value(&group, &[6.0_f64, 7.0, 3.0], &[1.0, 9.0, 5.0], 0),
        Ok(10.0)
    );
    // Same group, unknown z (exponent -1). Prototype x = 4: z = 4 / 2 = 2.
    assert_eq!(
        prototype_value(&group, &[6.0_f64, 7.0, 3.0], &[4.0, 9.0, 1.0], 2),
        Ok(2.0)
    );
}
