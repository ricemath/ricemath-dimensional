//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// The first invalid argument in signature order is reported, even if a numerator is zero.
/// An argument that becomes nonfinite after conversion to `f32` gives `InvalidInput`.
/// With valid finite arguments, result overflow gives `NoValue`.
///
/// # Examples
/// ```
/// use ricemath_dimensional::{mach, Error};
/// assert!(matches!(mach(1.0_f64, 0.0), Err(Error::InvalidInput { name: "c", .. })));
/// assert!(matches!(mach(f64::MAX, 0.5), Err(Error::NoValue { .. })));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, outside the domain of the function, a slice
    /// of the wrong length, or a text that does not follow the grammar. `name` is the
    /// argument as in the signature (`"vars"`, `"rho"`, `"text"`).
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but a result is not a finite value of the float type (an
    /// overflow), or an exact result does not fit in its integer type.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) const fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`] of an exact result that does not fit in its integer type.
pub(crate) const fn too_large() -> Error {
    Error::NoValue {
        reason: "an exact result does not fit in its integer type",
    }
}

/// The input rule of a float argument (design point G4 of `PLAN.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// Finite and greater than 0 (a property, a length, the acceleration of gravity).
    Positive,
    /// Finite and greater than or equal to 0 (a speed, a coefficient, a time, a frequency).
    NonNegative,
    /// Finite, any sign (a difference: of pressure, temperature or density; an expansion
    /// coefficient).
    Finite,
}

/// Checks `v` against `rule`; returns `v` or [`Error::InvalidInput`] with `name`.
pub(crate) fn check<T: Float>(name: &'static str, v: T, rule: Rule) -> Result<T, Error> {
    let ok = v.is_finite()
        && match rule {
            Rule::Positive => v > T::ZERO,
            Rule::NonNegative => v >= T::ZERO,
            Rule::Finite => true,
        };
    if ok {
        Ok(v)
    } else {
        Err(invalid(
            name,
            match rule {
                Rule::Positive => "must be finite and greater than 0",
                Rule::NonNegative => "must be finite and not negative",
                Rule::Finite => "must be finite",
            },
        ))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn finite<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Rule, check, finite, too_large};

    #[test]
    fn checks() {
        assert_eq!(check("l", 2.5_f64, Rule::Positive), Ok(2.5));
        assert!(matches!(
            check("l", 0.0_f64, Rule::Positive),
            Err(Error::InvalidInput { name: "l", .. })
        ));
        assert!(check("v", 0.0_f32, Rule::NonNegative).is_ok());
        assert!(check("v", -1e-30_f32, Rule::NonNegative).is_err());
        assert!(check("dt", -3.0_f64, Rule::Finite).is_ok());
        assert!(check("dt", f64::NAN, Rule::Finite).is_err());
        assert!(check("dt", f32::NEG_INFINITY, Rule::Finite).is_err());
        assert!(check("v", f64::INFINITY, Rule::NonNegative).is_err());
        assert!(check("l", f32::NAN, Rule::Positive).is_err());
    }

    #[test]
    fn value_checks() {
        assert_eq!(finite(0.5_f64), Ok(0.5));
        assert!(matches!(finite(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(finite(f32::NAN).is_err());
        assert!(matches!(too_large(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "l",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input l: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
