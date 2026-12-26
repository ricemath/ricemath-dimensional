//! The exact fraction of the exponents of the dimensionless groups (design point G6 of `PLAN.md`).
//!
//! The type is the shared [`Fraction`] of the number crate (alias `num_core`): two `i128`
//! parts, always reduced, with checked operations that give `None` when a result does not fit.
//! This library keeps its own limit: an exponent whose reduced numerator or denominator does
//! not fit in `i64` is [`Error::NoValue`], and a division by 0 is [`Error::InvalidInput`] with
//! the name `divisor`. Each result of this library goes through the private function [`fit`].

use num_core::Fraction;

use crate::error::{Error, invalid, too_large};

/// The one check of the `i64` limit: `None` or a part outside `i64` is [`Error::NoValue`].
pub(crate) fn fit(value: Option<Fraction>) -> Result<Fraction, Error> {
    let f = value.ok_or_else(too_large)?;
    i64::try_from(f.numer()).map_err(|_| too_large())?;
    i64::try_from(f.denom()).map_err(|_| too_large())?;
    Ok(f)
}

/// The numerator of a fitted fraction as `i64`.
pub(crate) fn numer64(f: Fraction) -> Result<i64, Error> {
    i64::try_from(f.numer()).map_err(|_| too_large())
}

/// The denominator of a fitted fraction as `i64`.
pub(crate) fn denom64(f: Fraction) -> Result<i64, Error> {
    i64::try_from(f.denom()).map_err(|_| too_large())
}

/// Makes `num / den` from `i64` parts with the rules of this library.
#[cfg(test)]
pub(crate) fn make(num: i64, den: i64) -> Result<Fraction, Error> {
    if den == 0 {
        return Err(invalid("divisor", "must not be 0"));
    }
    fit(Fraction::new(i128::from(num), i128::from(den)))
}

/// The quotient `a / b`; a divisor of 0 is [`Error::InvalidInput`] with the name `divisor`.
pub(crate) fn div(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    if b.is_zero() {
        return Err(invalid("divisor", "must not be 0"));
    }
    fit(a.checked_div(b))
}

/// The negative value of `a`.
pub(crate) fn neg(a: Fraction) -> Result<Fraction, Error> {
    fit(a.checked_neg())
}

/// The fused step `a - f * p` with `i128` intermediate results that must not overflow.
pub(crate) fn sub_mul(a: Fraction, f: Fraction, p: Fraction) -> Result<Fraction, Error> {
    let (an, ad) = (a.numer(), a.denom());
    let (fnum, fden) = (f.numer(), f.denom());
    let (pn, pd) = (p.numer(), p.denom());
    let den = fden.checked_mul(pd).ok_or_else(too_large)?;
    let left = an.checked_mul(den).ok_or_else(too_large)?;
    let right = fnum
        .checked_mul(pn)
        .and_then(|ce| ce.checked_mul(ad))
        .ok_or_else(too_large)?;
    let num = left.checked_sub(right).ok_or_else(too_large)?;
    let whole = ad.checked_mul(den).ok_or_else(too_large)?;
    fit(Fraction::new(num, whole))
}

#[cfg(test)]
mod tests {
    use super::{div, fit, make, neg, sub_mul};
    use crate::Error;
    use num_core::Fraction;

    fn r(n: i64, d: i64) -> Fraction {
        make(n, d).unwrap_or(Fraction::ZERO)
    }

    #[test]
    fn reduced_form() {
        assert_eq!((r(6, -4).numer(), r(6, -4).denom()), (-3, 2));
        assert_eq!(r(0, -5), Fraction::ZERO);
        assert!(r(4, 2).is_integer() && !r(1, 2).is_integer());
        assert!(Fraction::ZERO.is_zero() && !Fraction::ONE.is_zero());
        assert_eq!(Fraction::from_int(-7), r(-14, 2));
        assert!(matches!(
            make(1, 0),
            Err(Error::InvalidInput {
                name: "divisor",
                ..
            })
        ));
        assert!(matches!(make(i64::MIN, -1), Err(Error::NoValue { .. })));
        assert_eq!(r(i64::MIN, i64::MIN), Fraction::ONE);
    }

    #[test]
    fn arithmetic() {
        let (a, b) = (r(1, 2), r(-2, 3));
        assert_eq!(fit(a.checked_add(b)), Ok(r(-1, 6)));
        assert_eq!(fit(a.checked_sub(b)), Ok(r(7, 6)));
        assert_eq!(fit(a.checked_mul(b)), Ok(r(-1, 3)));
        assert_eq!(div(a, b), Ok(r(-3, 4)));
        assert_eq!(neg(b), Ok(r(2, 3)));
        assert!(div(a, Fraction::ZERO).is_err());
        assert!(neg(Fraction::from_int(i128::from(i64::MIN))).is_err());
        let big = Fraction::from_int(i128::from(i64::MAX));
        assert!(matches!(
            fit(big.checked_add(Fraction::ONE)),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(fit(big.checked_mul(r(1, i64::MAX))), Ok(Fraction::ONE));
    }

    #[test]
    fn fused_step() {
        // 1 - (2^40 / 3) * (3 / 2^40) = 0, with a product that does not fit in i64 unreduced.
        let f = r(1 << 40, 3);
        let p = r(3, 1 << 40);
        assert_eq!(sub_mul(Fraction::ONE, f, p), Ok(Fraction::ZERO));
        assert_eq!(sub_mul(r(5, 6), r(1, 2), r(1, 3)), Ok(r(2, 3)));
    }

    #[cfg(feature = "std")]
    #[test]
    fn display() {
        use std::string::ToString;
        assert_eq!(r(-3, 6).to_string(), "-1/2");
        assert_eq!(r(8, 2).to_string(), "4");
    }
}
