//! Exact rational numbers with `i64` numerator and denominator, for the exponents of the
//! dimensionless groups (design point G6 of `PLAN.md`).
//!
//! A [`Rational`] is always reduced: the denominator is greater than 0 and the greatest
//! common divisor of the numerator and the denominator is 1. Each operation computes in
//! `i128`, reduces, and gives [`Error::NoValue`] when the reduced result does not fit in
//! `i64`. Division by 0 gives [`Error::InvalidInput`] with the name `divisor`.

use core::fmt;

use crate::error::{Error, invalid, too_large};

/// An exact rational number `numer / denom`, always reduced, `denom > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    num: i64,
    den: i64,
}

/// The greatest common divisor of `|a|` and `|b|` (0 when both are 0).
const fn gcd(a: i128, b: i128) -> u128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Rational {
    /// 0.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// 1.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Stores a whole number as an exact fraction. Use it when a later calculation needs fractions.
    ///
    /// The integer `n`.
    ///
    /// # Usage
    /// Construct an exact whole number with denominator 1. Every `i64` is valid.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Rational;
    /// assert_eq!(Rational::from_int(-3).numer(), -3);
    /// ```
    ///
    /// # See also
    /// [`Self::new`] constructs a fraction with a chosen denominator.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalfrom_int](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalfrom_int).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::new`] when the denominator differs from one.
    /// Read about [rational number](https://en.wikipedia.org/wiki/Rational_number) on Wikipedia.
    #[must_use]
    pub const fn from_int(n: i64) -> Self {
        Self { num: n, den: 1 }
    }

    /// Makes an exact fraction from two whole numbers. Use it when rounding would lose information.
    ///
    /// The reduced value of `num / den`.
    ///
    /// # Usage
    ///
    /// Use it to build an exact fraction; for a whole number, [`Rational::from_int`] cannot fail.
    /// The result is in lowest terms with a positive denominator, so `2/-4` is `-1/2`.
    /// `den` must not be 0. Common mistake: passing a float; both arguments are `i64`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`divisor`) when `den` is 0; [`Error::NoValue`] when the
    /// reduced value does not fit (only `i64::MIN` over `-1` and the like).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::Rational;
    /// let r = Rational::new(2, -4).unwrap();
    /// assert_eq!((r.numer(), r.denom()), (-1, 2));
    /// assert!(Rational::new(1, 0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Rational::from_int`]: a whole number, no error.
    /// - [`Self::checked_div`]: divides two existing fractions.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalnew](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalnew).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Read its parts with [`crate::Rational::numer`] and [`crate::Rational::denom`].
    /// Read about [greatest common divisor](https://en.wikipedia.org/wiki/Greatest_common_divisor) on Wikipedia.
    pub fn new(num: i64, den: i64) -> Result<Self, Error> {
        Self::reduce(i128::from(num), i128::from(den))
    }

    /// Reduces `num / den` given in `i128`.
    fn reduce(num: i128, den: i128) -> Result<Self, Error> {
        if den == 0 {
            return Err(invalid("divisor", "must not be 0"));
        }
        let g = i128::try_from(gcd(num, den)).map_err(|_| too_large())?;
        let (mut n, mut d) = (num / g, den / g);
        if d < 0 {
            n = n.checked_neg().ok_or_else(too_large)?;
            d = d.checked_neg().ok_or_else(too_large)?;
        }
        Ok(Self {
            num: i64::try_from(n).map_err(|_| too_large())?,
            den: i64::try_from(d).map_err(|_| too_large())?,
        })
    }

    /// Reads the top number of an exact fraction. Use it to inspect or print the fraction.
    ///
    /// The numerator (its sign is the sign of the value).
    ///
    /// # Usage
    /// Read the signed numerator of the reduced fraction.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Rational;
    /// assert_eq!(Rational::new(2, -4).unwrap().numer(), -1);
    /// ```
    ///
    /// # See also
    /// [`Self::denom`] reads the positive denominator.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalnumer](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalnumer).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Read [`crate::Rational::denom`] too when displaying the fraction.
    /// Read about [rational number](https://en.wikipedia.org/wiki/Rational_number) on Wikipedia.
    #[must_use]
    pub const fn numer(self) -> i64 {
        self.num
    }

    /// Reads the bottom number of an exact fraction. Use it to inspect or print the fraction.
    ///
    /// The denominator (greater than 0).
    ///
    /// # Usage
    /// Read the positive denominator after reduction, which can differ from the input.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Rational;
    /// assert_eq!(Rational::new(2, -4).unwrap().denom(), 2);
    /// ```
    ///
    /// # See also
    /// [`Self::numer`] reads the signed numerator.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationaldenom](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationaldenom).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Pair it with [`crate::Rational::numer`] to reconstruct the fraction.
    /// Read about [rational number](https://en.wikipedia.org/wiki/Rational_number) on Wikipedia.
    #[must_use]
    pub const fn denom(self) -> i64 {
        self.den
    }

    /// Checks whether an exact fraction is zero. Use it before division or when testing a result.
    ///
    /// True for 0.
    ///
    /// # Usage
    /// Test exact zero without a floating-point comparison.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Rational;
    /// assert!(Rational::ZERO.is_zero());
    /// assert!(!Rational::ONE.is_zero());
    /// ```
    ///
    /// # See also
    /// [`Self::is_integer`] tests whether a fraction is a whole number.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalis_zero](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalis_zero).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::is_integer`] to test a different property of the stored fraction.
    /// Read about [rational number](https://en.wikipedia.org/wiki/Rational_number) on Wikipedia.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    /// Checks whether an exact fraction is a whole number. Use it before treating a fraction as an integer.
    ///
    /// True when the value is an integer (the denominator is 1).
    ///
    /// # Usage
    /// Test whether a reduced fraction is a whole number, including zero.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Rational;
    /// assert!(Rational::new(4, 2).unwrap().is_integer());
    /// assert!(!Rational::new(1, 2).unwrap().is_integer());
    /// ```
    ///
    /// # See also
    /// [`Self::from_int`] constructs a whole number; [`Self::denom`] reads the denominator.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalis_integer](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalis_integer).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::numer`] to read that whole number after this test succeeds.
    /// Read about [rational number](https://en.wikipedia.org/wiki/Rational_number) on Wikipedia.
    #[must_use]
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    /// Lets you add exact fractions without rounding. Use it when you need to detect a result that is too large.
    ///
    /// `self + other`.
    ///
    /// # Usage
    ///
    /// Use it for exact arithmetic on exponents where a float would round. The operation is exact
    /// and the result is reduced. Both operands are always valid; only a result outside `i64`
    /// fails. Common mistake: ignoring the `Result`; large numerators can overflow.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the reduced sum does not fit in `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::Rational;
    /// let half = Rational::new(1, 2).unwrap();
    /// let third = Rational::new(1, 3).unwrap();
    /// assert_eq!(half.checked_add(third), Rational::new(5, 6));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_sub`]: the difference.
    /// - [`Self::checked_neg`]: the sign change.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalchecked_add](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalchecked_add).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::new`] to construct the operands and [`crate::Rational::numer`] to inspect the result.
    /// Read about [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) on Wikipedia.
    pub fn checked_add(self, other: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide(other);
        Self::reduce(a * d + c * b, b * d)
    }

    /// Lets you subtract exact fractions without rounding. Use it when you need to detect a result that is too large.
    ///
    /// `self - other`.
    ///
    /// # Usage
    ///
    /// Use it for exact arithmetic on exponents where a float would round. The operation is exact
    /// and the result is reduced. Both operands are always valid; only a result outside `i64`
    /// fails. Common mistake: ignoring the `Result`; large numerators can overflow.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the reduced difference does not fit in `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::Rational;
    /// let half = Rational::new(1, 2).unwrap();
    /// let third = Rational::new(1, 3).unwrap();
    /// assert_eq!(half.checked_sub(third), Rational::new(1, 6));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_add`]: the sum.
    /// - [`Self::checked_neg`]: the sign change.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalchecked_sub](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalchecked_sub).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::new`] to construct the operands and [`crate::Rational::numer`] to inspect the result.
    /// Read about [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) on Wikipedia.
    pub fn checked_sub(self, other: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide(other);
        Self::reduce(a * d - c * b, b * d)
    }

    /// Lets you multiply exact fractions without rounding. Use it when you need to detect a result that is too large.
    ///
    /// `self * other`.
    ///
    /// # Usage
    ///
    /// Use it for exact arithmetic on exponents where a float would round. The operation is exact
    /// and the result is reduced. Both operands are always valid; only a result outside `i64`
    /// fails. Common mistake: ignoring the `Result`; large numerators can overflow.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the reduced product does not fit in `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::Rational;
    /// let half = Rational::new(1, 2).unwrap();
    /// let two_thirds = Rational::new(2, 3).unwrap();
    /// assert_eq!(half.checked_mul(two_thirds), Rational::new(1, 3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_div`]: the quotient.
    /// - [`Self::checked_neg`]: the sign change.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalchecked_mul](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalchecked_mul).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::new`] to construct the operands and [`crate::Rational::numer`] to inspect the result.
    /// Read about [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) on Wikipedia.
    pub fn checked_mul(self, other: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide(other);
        Self::reduce(a * c, b * d)
    }

    /// Lets you divide exact fractions without rounding. Use it when you need to detect a result that is too large.
    ///
    /// `self / other`.
    ///
    /// # Usage
    ///
    /// Use it for the exact quotient of two fractions. `other` must not be [`Rational::ZERO`].
    /// The result is reduced with a positive denominator. Common mistake: dividing by a value
    /// that came out as 0 from an earlier step; check with [`Rational::is_zero`].
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`divisor`) when `other` is 0; [`Error::NoValue`] when the
    /// reduced quotient does not fit in `i64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::Rational;
    /// let half = Rational::new(1, 2).unwrap();
    /// let quarter = Rational::new(1, 4).unwrap();
    /// assert_eq!(half.checked_div(quarter), Ok(Rational::from_int(2)));
    /// assert!(half.checked_div(Rational::ZERO).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_mul`]: the product.
    /// - [`Rational::new`]: builds a fraction from two integers.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalchecked_div](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalchecked_div).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::new`] to construct the operands and [`crate::Rational::numer`] to inspect the result.
    /// Read about [Fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) on Wikipedia.
    pub fn checked_div(self, other: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide(other);
        Self::reduce(a * d, b * c)
    }

    /// Reverses the sign of an exact fraction. Use it when changing the direction of a signed result.
    ///
    /// `-self`.
    ///
    /// # Usage
    ///
    /// Use it to flip the sign exactly. Only a numerator of `i64::MIN` fails. To subtract
    /// two fractions, call [`Self::checked_sub`] instead. Common mistake: ignoring the `Result`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] for the numerator `i64::MIN`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::Rational;
    /// let half = Rational::new(1, 2).unwrap();
    /// assert_eq!(half.checked_neg(), Rational::new(-1, 2));
    /// assert!(Rational::from_int(i64::MIN).checked_neg().is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::checked_sub`]: subtracts one fraction from another.
    /// - [`Self::checked_add`]: the sum.
    ///
    /// # References
    /// Method: [docs/methods/rational.md#rationalchecked_neg](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/rational.md#rationalchecked_neg).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Rational::checked_sub`] to subtract a fraction from another directly.
    /// Read about [fraction arithmetic](https://en.wikipedia.org/wiki/Fraction) on Wikipedia.
    pub fn checked_neg(self) -> Result<Self, Error> {
        Self::reduce(-i128::from(self.num), i128::from(self.den))
    }

    /// `self - f * p` in one step: computed in `i128` and reduced once, so that the product
    /// `f * p` does not need to fit in `i64` (design point G6: the elimination step).
    pub(crate) fn sub_mul(self, f: Self, p: Self) -> Result<Self, Error> {
        let (a, b) = (i128::from(self.num), i128::from(self.den));
        let (c, d) = (i128::from(f.num), i128::from(f.den));
        let (e, g) = (i128::from(p.num), i128::from(p.den));
        let den = d.checked_mul(g).ok_or_else(too_large)?;
        let left = a.checked_mul(den).ok_or_else(too_large)?;
        let right = c
            .checked_mul(e)
            .and_then(|ce| ce.checked_mul(b))
            .ok_or_else(too_large)?;
        let num = left.checked_sub(right).ok_or_else(too_large)?;
        Self::reduce(num, b.checked_mul(den).ok_or_else(too_large)?)
    }

    /// The four parts of `self` and `other` in `i128` (their products cannot overflow).
    fn wide(self, other: Self) -> (i128, i128, i128, i128) {
        (
            i128::from(self.num),
            i128::from(self.den),
            i128::from(other.num),
            i128::from(other.den),
        )
    }
}

impl fmt::Display for Rational {
    /// `p` for an integer, else `p/q`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Rational;
    use crate::Error;

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap_or(Rational::ZERO)
    }

    #[test]
    fn reduced_form() {
        assert_eq!((r(6, -4).numer(), r(6, -4).denom()), (-3, 2));
        assert_eq!(r(0, -5), Rational::ZERO);
        assert!(r(4, 2).is_integer() && !r(1, 2).is_integer());
        assert!(Rational::ZERO.is_zero() && !Rational::ONE.is_zero());
        assert_eq!(Rational::from_int(-7), r(-14, 2));
        assert!(matches!(
            Rational::new(1, 0),
            Err(Error::InvalidInput {
                name: "divisor",
                ..
            })
        ));
        assert!(matches!(
            Rational::new(i64::MIN, -1),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(r(i64::MIN, i64::MIN), Rational::ONE);
    }

    #[test]
    fn arithmetic() {
        let (a, b) = (r(1, 2), r(-2, 3));
        assert_eq!(a.checked_add(b), Ok(r(-1, 6)));
        assert_eq!(a.checked_sub(b), Ok(r(7, 6)));
        assert_eq!(a.checked_mul(b), Ok(r(-1, 3)));
        assert_eq!(a.checked_div(b), Ok(r(-3, 4)));
        assert_eq!(b.checked_neg(), Ok(r(2, 3)));
        assert!(a.checked_div(Rational::ZERO).is_err());
        assert!(Rational::from_int(i64::MIN).checked_neg().is_err());
        let big = Rational::from_int(i64::MAX);
        assert!(matches!(
            big.checked_add(Rational::ONE),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(big.checked_mul(r(1, i64::MAX)), Ok(Rational::ONE));
    }

    #[test]
    fn fused_step() {
        // 1 - (2^40 / 3) * (3 / 2^40) = 0, with a product that does not fit in i64 unreduced.
        let f = r(1 << 40, 3);
        let p = r(3, 1 << 40);
        assert_eq!(Rational::ONE.sub_mul(f, p), Ok(Rational::ZERO));
        assert_eq!(r(5, 6).sub_mul(r(1, 2), r(1, 3)), Ok(r(2, 3)));
    }

    #[cfg(feature = "std")]
    #[test]
    fn display() {
        use std::string::ToString;
        assert_eq!(r(-3, 6).to_string(), "-1/2");
        assert_eq!(r(8, 2).to_string(), "4");
    }
}
