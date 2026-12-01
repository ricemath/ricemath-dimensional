//! The scaled product of powers: the method of every named number (design point G5 of
//! `PLAN.md`).
//!
//! The product is kept as a mantissa `m` with `0.5 <= |m| < 1` and a binary exponent `e`.
//! Start with `m = 1`, `e = 0`. For each numerator factor `x` in order: `(fx, ex) = frexp(x)`,
//! `(m, em) = frexp(m * fx)`, `e = e + ex + em`. For each denominator factor `x` in order:
//! `(fx, ex) = frexp(x)`, `(m, em) = frexp(m / fx)`, `e = e + em - ex`. The value is
//! `ldexp(m, e)`. Each step rounds once (the product or the quotient of two mantissas); `frexp`
//! is exact, so no intermediate value can overflow or underflow. A plain product (for example
//! `rho * v * l / mu`) overflows `f32` for large factors and underflows for small factors even
//! when the value is a normal number: the fixtures hold such rows.

use crate::error::{Error, finite};
use crate::float::Float;

/// The mantissa and the exponent of `prod(num) / prod(den)`.
fn scaled<T: Float>(num: &[T], den: &[T]) -> (T, i32) {
    let mut m = T::ONE;
    let mut e: i32 = 0;
    for &x in num {
        let (fx, ex) = x.frexp();
        let (mm, em) = (m * fx).frexp();
        m = mm;
        e = e.saturating_add(ex).saturating_add(em);
    }
    for &x in den {
        let (fx, ex) = x.frexp();
        let (mm, em) = (m / fx).frexp();
        m = mm;
        e = e.saturating_add(em).saturating_sub(ex);
    }
    (m, e)
}

/// `prod(num) / prod(den)` by the scaled method; [`Error::NoValue`] when the value is not
/// finite in the type. A factor of `den` must not be 0 (the input rules of the callers).
pub(crate) fn ratio<T: Float>(num: &[T], den: &[T]) -> Result<T, Error> {
    let (m, e) = scaled(num, den);
    finite(m.ldexp(e))
}

/// `sqrt(prod(num) / prod(den))` by the scaled method: an odd exponent becomes even
/// (`m = 2 m`, `e = e - 1`), then `ldexp(sqrt(m), e / 2)`. The quotient must not be negative.
pub(crate) fn sqrt_ratio<T: Float>(num: &[T], den: &[T]) -> Result<T, Error> {
    let (mut m, mut e) = scaled(num, den);
    if e % 2 != 0 {
        m = m * T::TWO;
        e -= 1;
    }
    finite(m.sqrt().ldexp(e / 2))
}

#[cfg(test)]
mod tests {
    use super::{ratio, sqrt_ratio};

    fn bits(r: Result<f64, crate::Error>) -> u64 {
        r.map_or(u64::MAX, f64::to_bits)
    }

    #[test]
    fn exact_cases() {
        assert_eq!(bits(ratio(&[3.0, 4.0], &[2.0])), 6.0_f64.to_bits());
        assert_eq!(bits(ratio(&[-3.0], &[0.5, 0.5])), (-12.0_f64).to_bits());
        assert_eq!(bits(ratio(&[0.0, 1e300], &[1e-300])), 0.0_f64.to_bits());
        assert_eq!(bits(sqrt_ratio(&[2.0, 4.5], &[1.0])), 3.0_f64.to_bits());
        assert_eq!(bits(sqrt_ratio(&[8.0], &[2.0])), 2.0_f64.to_bits());
    }

    #[test]
    fn no_intermediate_overflow() {
        let r = ratio(&[1e30_f32, 1e30, 1.0], &[1e25_f32]).unwrap_or(0.0);
        assert!((r - 1e35).abs() <= 1e35 * 4.0 * f32::EPSILON, "{r}");
        let r = ratio(&[1e-30_f32, 1e-30], &[1e-35_f32]).unwrap_or(0.0);
        assert!((r - 1e-25).abs() <= 1e-25 * 4.0 * f32::EPSILON, "{r}");
        assert!(ratio(&[1e30_f32, 1e30], &[1.0_f32]).is_err());
        let r = sqrt_ratio(&[1e30_f32, 1e30], &[1e20_f32, 1e20]).unwrap_or(0.0);
        assert!((r - 1e10).abs() <= 1e10 * 4.0 * f32::EPSILON, "{r}");
    }
}
