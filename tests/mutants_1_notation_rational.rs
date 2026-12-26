//! Tests that pin exact results of `Fraction` subtraction and the dimension notation edges.

use ricemath_dimensional::notation::{format_dimension, parse_dimension};
use ricemath_dimensional::{Dimension, Error, Fraction};

fn r(n: i128, d: i128) -> Fraction {
    Fraction::new(n, d).expect("test fraction must be representable")
}

#[test]
fn subtraction_with_unequal_denominators_is_exact() {
    assert_eq!(r(3, 4).checked_sub(r(1, 6)), Some(r(7, 12)));
    assert_eq!(r(1, 6).checked_sub(r(3, 4)), Some(r(-7, 12)));
    assert_eq!(r(1, 3).checked_sub(r(1, 3)), Some(Fraction::ZERO));
    assert_eq!(r(5, 7).checked_sub(Fraction::ZERO), Some(r(5, 7)));
}

#[test]
fn reduced_results_have_positive_denominators() {
    let x = r(1, -3);
    assert_eq!((x.numer(), x.denom()), (-1, 3));
    let y = r(-4, -6);
    assert_eq!((y.numer(), y.denom()), (2, 3));
    assert_eq!(r(1, 2).checked_sub(r(3, 2)), Some(Fraction::from_int(-1)));
}

#[test]
fn format_and_parse_negative_and_signed_exponents() {
    let mut buf = [0_u8; 64];
    let d = Dimension::PRESSURE;
    assert_eq!(parse_dimension("M L^-1 T^-2"), Ok(d));
    assert_eq!(format_dimension(d, &mut buf), Ok("M L^-1 T^-2"));
    assert_eq!(parse_dimension("L^+2"), Ok(Dimension::AREA));
    assert_eq!(parse_dimension("L^2"), Ok(Dimension::AREA));
    for bad in ["L^", "L^+", "L^-", "L^x", "L^+-2", "L^2x", "L^ 2"] {
        assert_eq!(
            parse_dimension(bad),
            Err(Error::InvalidInput {
                name: "text",
                reason: "must follow the dimension notation grammar",
            }),
            "{bad}",
        );
    }
}

#[test]
fn subtraction_checks_the_reduced_integer_boundary() {
    let maximum = Fraction::from_int(i128::from(i64::MAX));
    let minimum = Fraction::from_int(i128::from(i64::MIN));
    assert_eq!(maximum.checked_sub(Fraction::ZERO), Some(maximum));
    assert_eq!(minimum.checked_sub(Fraction::ZERO), Some(minimum));
    // The shared type holds `i128` parts: the result is exact. The `i64` limit of this
    // library is checked where a result of this library is made (see tests/core_fraction.rs).
    assert_eq!(
        maximum.checked_sub(Fraction::from_int(-1)),
        Some(Fraction::from_int(i128::from(i64::MAX) + 1))
    );
    assert_eq!(
        minimum.checked_sub(Fraction::ONE),
        Some(Fraction::from_int(i128::from(i64::MIN) - 1))
    );
}
