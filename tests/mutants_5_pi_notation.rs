//! Boundary checks for the fifth mutation group (pi, notation, rational).
//!
//! The eight mutants that the tests did not catch are equivalent through the
//! public API; see `docs/mutants/5-pi-notation.md`. These tests pin the limits
//! that the equivalence argument uses: the most slots that `pi_value` and
//! `prototype_value` can fill on one side of the product, and `gcd` with equal
//! operands (the input of the timed-out `%` to `/` mutant).
//! All reference values are exact powers of two.

use ricemath_dimensional::Fraction;
use ricemath_dimensional::pi::{pi_value, prototype_value};

fn exponents(value: i64) -> [Fraction; 16] {
    [Fraction::from_int(i128::from(value)); 16]
}

fn power_of_two(exponent: i32) -> f64 {
    libm::ldexp(1.0, exponent)
}

#[test]
fn pi_value_fills_512_numerator_slots() {
    // 16 variables, each 2^16: the product is 2^256, exact in f64.
    assert_eq!(
        pi_value(&exponents(16), &[2.0_f64; 16]),
        Ok(power_of_two(256))
    );
}

#[test]
fn pi_value_fills_512_denominator_slots() {
    // 16 variables, each 2^-16: the product is 2^-256, exact in f64.
    assert_eq!(
        pi_value(&exponents(-16), &[2.0_f64; 16]),
        Ok(power_of_two(-256))
    );
}

#[test]
fn prototype_value_with_fifteen_known_exponents_of_magnitude_16() {
    // pi = x * y1^16 * ... * y15^16. Model: x = 2, every y = 2, so pi = 2^241.
    // Prototype: every y = 1, so x = 2^241.
    let mut group = exponents(16);
    group[0] = Fraction::ONE;
    let mut prototype = [1.0_f64; 16];
    prototype[0] = 7.0;
    assert_eq!(
        prototype_value(&group, &[2.0_f64; 16], &prototype, 0),
        Ok(power_of_two(241))
    );
    // pi = x^-1 * y1^-16 * ... * y15^-16. Model pi = 2^-241, prototype y = 1,
    // so x^-1 = 2^-241 and x = 2^241.
    let mut group = exponents(-16);
    group[0] = Fraction::from_int(-1);
    assert_eq!(
        prototype_value(&group, &[2.0_f64; 16], &prototype, 0),
        Ok(power_of_two(241))
    );
}

#[test]
fn equal_numerator_and_denominator_reduce_to_one() {
    // gcd(a, a) = a: the loop of `gcd` runs one step and stops.
    assert_eq!(Fraction::new(7, 7), Some(Fraction::ONE));
    assert_eq!(Fraction::new(-7, -7), Some(Fraction::ONE));
    assert_eq!(Fraction::new(1, 1), Some(Fraction::ONE));
    let half = Fraction::new(-4, -8).unwrap();
    assert_eq!((half.numer(), half.denom()), (1, 2));
}
