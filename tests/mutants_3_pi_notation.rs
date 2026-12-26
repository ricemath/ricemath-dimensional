//! Boundary checks supporting the equivalence analysis of the third mutation group.

use ricemath_dimensional::notation::{format_dimension, parse_dimension};
use ricemath_dimensional::pi::{pi_value, prototype_value};
use ricemath_dimensional::{Dimension, Error, Fraction, MAX_VARIABLES};

#[test]
fn zero_exponents_are_omitted_from_notation() {
    let mut buffer = [0; 32];
    assert_eq!(
        format_dimension(Dimension::DIMENSIONLESS, &mut buffer),
        Ok("1")
    );
    let dimension = Dimension {
        exponents: [0, -1, 0, 1, 0, 2, 0],
    };
    assert_eq!(format_dimension(dimension, &mut buffer), Ok("L^-1 I N^2"));
}

#[test]
fn exponent_syntax_and_integer_parser_agree_at_boundaries() {
    for text in [
        "M^",
        "M^+",
        "M^-",
        "M^++1",
        "M^+-1",
        "M^--1",
        "M^-+1",
        "M^1a",
        "M^１",
        "M^2147483648",
        "M^-2147483649",
    ] {
        assert_eq!(
            parse_dimension(text),
            Err(Error::InvalidInput {
                name: "text",
                reason: "must follow the dimension notation grammar",
            }),
            "{text}"
        );
    }
    for (text, exponent) in [
        ("M^+000", 0),
        ("M^-000", 0),
        ("M^+2147483647", i32::MAX),
        ("M^-2147483648", i32::MIN),
    ] {
        assert_eq!(
            parse_dimension(text),
            Ok(Dimension {
                exponents: [exponent, 0, 0, 0, 0, 0, 0],
            })
        );
    }
}

#[test]
fn maximum_group_uses_every_factor_in_both_directions() {
    // A single 2 raised to +/-16 is exactly representable; move it through every slot.
    for exponent in [-16, 16] {
        let group = [Fraction::from_int(exponent); MAX_VARIABLES];
        let expected: f64 = if exponent > 0 { 65536.0 } else { 1.0 / 65536.0 };
        for index in 0..MAX_VARIABLES {
            let mut values = [1.0_f64; MAX_VARIABLES];
            values[index] = 2.0;
            assert_eq!(
                pi_value(&group, &values).unwrap().to_bits(),
                expected.to_bits()
            );
        }
    }
}

#[test]
fn prototype_keeps_all_factors_for_either_unknown_sign() {
    for exponent in [-16, 16] {
        for sign in [-1, 1] {
            for unknown in 0..MAX_VARIABLES {
                let mut group = [Fraction::from_int(exponent); MAX_VARIABLES];
                group[unknown] = Fraction::from_int(sign);
                let mut model = [1.0_f64; MAX_VARIABLES];
                model[unknown] = 2.0;
                for index in 0..MAX_VARIABLES {
                    if index == unknown {
                        continue;
                    }
                    let mut prototype = [1.0; MAX_VARIABLES];
                    prototype[index] = 2.0;
                    // x^sign * 2^exponent = 2^sign, so x is 2^(1-exponent/sign).
                    let expected: f64 = if exponent == 16 * sign {
                        1.0 / 32768.0
                    } else {
                        131_072.0
                    };
                    assert_eq!(
                        prototype_value(&group, &model, &prototype, unknown)
                            .unwrap()
                            .to_bits(),
                        expected.to_bits()
                    );
                }
            }
        }
    }
}

#[test]
fn zero_powers_ignore_extreme_values_in_both_float_types() {
    let group = [Fraction::ZERO, Fraction::ONE, Fraction::ZERO];
    assert_eq!(
        pi_value(&group, &[f64::MAX, 2.0, f64::from_bits(1)])
            .unwrap()
            .to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        pi_value(&group, &[f32::MAX, 2.0, f32::from_bits(1)])
            .unwrap()
            .to_bits(),
        2.0_f32.to_bits()
    );
    assert_eq!(
        prototype_value(&group, &[f64::MAX, 2.0, 1.0], &[1.0, 8.0, f64::MAX], 1),
        Ok(2.0)
    );
    assert_eq!(
        prototype_value(&group, &[f32::MAX, 2.0, 1.0], &[1.0, 8.0, f32::MAX], 1),
        Ok(2.0)
    );
}

#[test]
fn reduced_denominators_are_nonzero_including_zero_numerators() {
    for numerator in [i64::MIN, -1, 0, 1, i64::MAX] {
        for denominator in [i64::MIN, -1, 1, i64::MAX] {
            if let Some(value) = Fraction::new(i128::from(numerator), i128::from(denominator)) {
                assert!(value.denom() > 0);
                if numerator == 0 {
                    assert_eq!(value, Fraction::ZERO);
                }
            }
        }
        // The shared type refuses a divisor of 0 with `None`; the error name `divisor` is
        // given by the C and wasm adapters of this library.
        assert_eq!(Fraction::new(i128::from(numerator), 0), None);
    }
}
