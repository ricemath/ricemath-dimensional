//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`), and the exact helpers
//! `frexp` and `ldexp`, go through the crate `libm`, so a function gives the same bits on every
//! platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    /// The private marker that prevents external implementations.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Float;
    /// assert_eq!(<f64 as Float>::ONE, 1.0);
    /// ```
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// # Examples
/// ```
/// use ricemath_dimensional::Float;
/// let value = <f32 as Float>::from_f64(4.0);
/// assert_eq!(Float::sqrt(value), 2.0_f32);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// Changes a number to the float type you chose. Use it in code that supports both float types.
    ///
    /// The value nearest to `v`.
    ///
    /// # How it fits
    /// Use [`crate::Float::is_finite`] to check the converted value and [`crate::Float::to_f64`] to widen it again.
    /// Read about [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// Reads a float as a wider number. Use it when you need an exact conversion to `f64`.
    ///
    /// The value as `f64` (exact).
    ///
    /// # How it fits
    /// Use [`crate::Float::from_f64`] for conversion in the other direction.
    /// Read about [Floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
    #[must_use]
    fn to_f64(self) -> f64;
    /// Removes the sign from a number. Use it when only the size matters.
    ///
    /// The absolute value.
    ///
    /// # How it fits
    /// Use [`crate::Float::is_finite`] if the result must exclude infinity and NaN.
    /// Read about [sign bit](https://en.wikipedia.org/wiki/Sign_bit) on Wikipedia.
    #[must_use]
    fn abs(self) -> Self;
    /// Finds a number whose square matches the input. Use it when a calculation needs a square root.
    ///
    /// The square root (libm).
    ///
    /// # How it fits
    /// Use [`crate::Float::is_finite`] to reject NaN or infinity after the call.
    /// Read about [square-root method](https://en.wikipedia.org/wiki/Square_root) on Wikipedia.
    #[must_use]
    fn sqrt(self) -> Self;
    /// Separates a number into a small fraction and a power of two. Use it to calculate with very large or small numbers.
    ///
    /// The mantissa `m` and the exponent `e` with `self = m * 2^e`, `0.5 <= |m| < 1` (libm
    /// `frexp`); `(0, 0)` for 0. Exact.
    ///
    /// # How it fits
    /// Use [`crate::Float::ldexp`] to restore the value from the returned fraction and exponent.
    /// Read about [binary split](https://en.wikipedia.org/wiki/Frexp) on Wikipedia.
    #[must_use]
    fn frexp(self) -> (Self, i32);
    /// Changes the size of a number by a power of two. Use it to restore a value after a scaled calculation.
    ///
    /// `self * 2^e` (libm `ldexp`): exact unless the result overflows or is subnormal.
    ///
    /// # How it fits
    /// Use [`crate::Float::frexp`] to split a value and [`crate::Float::is_finite`] to check the restored result.
    /// Read about [Binary scaling](https://en.wikipedia.org/wiki/C_mathematical_functions) on Wikipedia.
    #[must_use]
    fn ldexp(self, e: i32) -> Self;
    /// Checks whether a float is an ordinary bounded number. Use it before a calculation that cannot accept infinity or an undefined value.
    ///
    /// True when the value is neither infinite nor NaN.
    ///
    /// # How it fits
    /// Use it after [`crate::Float::from_f64`] or [`crate::Float::ldexp`] when a later calculation requires finite values.
    /// Read about [Floating-point classification](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
    #[must_use]
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $frexp:path, $ldexp:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn frexp(self) -> (Self, i32) {
                $frexp(self)
            }
            #[inline]
            fn ldexp(self, e: i32) -> Self {
                $ldexp(self, e)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "intentional native narrowing preserves IEEE 754 rounding, overflow and underflow"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    f32_from_f64,
    f64::from,
    libm::sqrtf,
    libm::frexpf,
    libm::ldexpf
);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    libm::sqrt,
    libm::frexp,
    libm::ldexp
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(2.25_f32), 1.5));
        let (m, e) = Float::frexp(12.0_f64);
        assert!(same(m, 0.75) && e == 4);
        let (m, e) = Float::frexp(-0.375_f32);
        assert!(same(m, -0.75) && e == -1);
        let (m, e) = Float::frexp(0.0_f64);
        assert!(same(m, 0.0) && e == 0);
        assert!(same(Float::ldexp(0.75_f64, 4), 12.0));
        assert!(same(Float::ldexp(0.5_f32, 129), f32::INFINITY));
        assert!(same(Float::ldexp(0.5_f32, -148), f32::from_bits(1)));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::ONE, 2.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
    }
}
