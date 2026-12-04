//! Given exponent limits, when pi groups are evaluated, then exact values and errors agree.
use ricemath_dimensional::pi::{pi_value, prototype_value};
use ricemath_dimensional::{Error, Float, Rational};

fn exponent_boundaries<T: Float>() {
    // Given integral and half-integral exponents at both signs of the allowed boundary,
    // when the base is four, then the result is the exact corresponding power of two.
    for (numerator, denominator, expected) in [
        (16, 1, 4_294_967_296.0_f64),
        (-16, 1, 1.0 / 4_294_967_296.0),
        (31, 2, 2_147_483_648.0),
        (-31, 2, 1.0 / 2_147_483_648.0),
    ] {
        let exponent = Rational::new(numerator, denominator).unwrap();
        let value = pi_value(&[exponent], &[T::from_f64(4.0)]).unwrap();
        assert_eq!(value.to_f64().to_bits(), expected.to_bits());

        // Solving x * 4^exponent = 1 gives the reciprocal, also an exact power of two.
        let group = [Rational::ONE, exponent];
        let model = [T::ONE; 2];
        let prototype = [T::ONE, T::from_f64(4.0)];
        let solved = prototype_value(&group, &model, &prototype, 0).unwrap();
        assert_eq!(solved.to_f64().to_bits(), (1.0 / expected).to_bits());
    }
}

#[test]
fn allowed_exponent_boundaries_have_exact_values() {
    exponent_boundaries::<f32>();
    exponent_boundaries::<f64>();
}

fn rejected_exponents<T: Float>() {
    // Given exponents just beyond either bound, when values are invalid too,
    // then group validation wins for both public entry points.
    for (numerator, denominator) in [(17, 1), (-17, 1), (33, 2), (-33, 2)] {
        let exponent = Rational::new(numerator, denominator).unwrap();
        let invalid = T::from_f64(f64::NAN);
        for result in [
            pi_value(&[exponent], &[invalid]),
            prototype_value(&[Rational::ONE, exponent], &[invalid; 2], &[invalid; 2], 0),
        ] {
            assert_eq!(
                result,
                Err(Error::InvalidInput {
                    name: "group",
                    reason: "requires half-integers within +/-16",
                })
            );
        }
    }
}

#[test]
fn exponents_outside_bounds_report_group_before_values() {
    rejected_exponents::<f32>();
    rejected_exponents::<f64>();
}

// Reuse the relevant regression suites in one executable to keep mutation builds small.
#[path = "mutants_1_notation_rational.rs"]
mod rational_regressions;
#[path = "notation.rs"]
mod notation_regressions;
#[path = "pi.rs"]
mod group_regressions;
#[path = "repeating.rs"]
mod repeating_regressions;
#[path = "similarity.rs"]
mod similarity_regressions;
