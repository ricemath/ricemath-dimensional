//! Optional first-order uncertainty for independent or correlated real inputs.
//! Nominal values always come from the corresponding plain call.
use crate::{Error, Float};
use core::fmt;

/// A value and its standard deviation, in the same units.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::Measured;
/// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().value(), 2.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}
impl<T: Float> Measured<T> {
    /// Checks a standard deviation; the receiving function checks the value.
    /// # Usage
    /// Supply uncertainty in the same unit as the value.
    /// # Errors
    /// Returns `BadStdDev` for a negative or nonfinite standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_dimensional::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, 0.1).is_ok());
    /// ```
    /// # See also
    /// [`Self::exact`]
    ///
    /// # References
    /// Method: [docs/methods/uncertain.md#measurednew](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/uncertain.md#measurednew).
    /// Sources: no outside source (a definition of this library). Status: complete.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        check_std_dev(std_dev, "")?;
        Ok(Self { value, std_dev })
    }
    /// Marks an input as exact.
    /// # Usage
    /// Use for an input with zero standard deviation.
    /// # Examples
    /// ```
    /// use ricemath_dimensional::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::new`]
    ///
    /// # References
    /// Method: [docs/methods/uncertain.md#measuredexact](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/uncertain.md#measuredexact).
    /// Sources: no outside source (a definition of this library). Status: complete.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
    /// Reads the nominal value.
    /// # Usage
    /// Pass it to a plain function for the nominal calculation.
    /// # Examples
    /// ```
    /// use ricemath_dimensional::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).value(), 1.0);
    /// ```
    /// # See also
    /// [`Self::std_dev`]
    ///
    /// # References
    /// Method: [docs/methods/uncertain.md#measuredvalue](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/uncertain.md#measuredvalue).
    /// Sources: no outside source (a definition of this library). Status: complete.
    #[must_use]
    pub fn value(self) -> T {
        self.value
    }
    /// Reads the standard deviation.
    /// # Usage
    /// It has the same unit as the nominal value.
    /// # Examples
    /// ```
    /// use ricemath_dimensional::uncertain::Measured;
    /// assert_eq!(Measured::exact(1.0_f64).std_dev(), 0.0);
    /// ```
    /// # See also
    /// [`Self::value`]
    ///
    /// # References
    /// Method: [docs/methods/uncertain.md#measuredstd_dev](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/uncertain.md#measuredstd_dev).
    /// Sources: no outside source (a definition of this library). Status: complete.
    #[must_use]
    pub fn std_dev(self) -> T {
        self.std_dev
    }
}
/// Classification of a successful result's warning.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::WarningKind;
/// assert_eq!(WarningKind::NearLimit, WarningKind::NearLimit);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarningKind {
    /// An input's two-standard-deviation interval reaches a domain boundary.
    NearLimit,
}
/// A warning naming the affected input.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::{Warning, WarningKind};
/// let w = Warning { kind: WarningKind::NearLimit, input: "v" };
/// assert_eq!(w.to_string(), "near_limit: v");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// Classification.
    pub kind: WarningKind,
    /// Input name in the plain signature.
    pub input: &'static str,
}
impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}
/// A nominal result and its first-order standard deviation.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::Uncertain;
/// let u = Uncertain { value: 1.0_f64, std_dev: 0.5, warning: None };
/// assert_eq!(u.to_string(), "1 +/- 0.5");
/// ```
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// Exactly the plain result, including its rounding.
    pub value: T,
    /// Standard deviation in the output's unit.
    pub std_dev: T,
    /// First input near a domain limit, in signature order.
    pub warning: Option<Warning>,
}
impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(warning) = self.warning {
            write!(f, " (warning: {warning})")?;
        }
        Ok(())
    }
}
/// A field for which linear uncertainty cannot be supplied.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::Unavailable;
/// assert_eq!(Unavailable { reason: "x" }.to_string(), "unavailable: x");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Explanation, naming the input when a slope is unavailable.
    pub reason: &'static str,
}
impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}
impl core::error::Error for Unavailable {}
/// One output in an operation with multiple outputs.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::{Field, Unavailable};
/// let f: Field<f64> = Err(Unavailable { reason: "jump" });
/// assert!(f.is_err());
/// ```
pub type Field<T> = Result<Uncertain<T>, Unavailable>;
/// Failure of an uncertainty calculation; plain errors are preserved.
/// # Examples
/// ```
/// use ricemath_dimensional::uncertain::{Measured, UncertainError};
/// let e = Measured::new(1.0_f64, -1.0).unwrap_err();
/// assert!(matches!(e, UncertainError::BadStdDev { .. }));
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncertainError {
    /// A standard deviation is negative or nonfinite.
    BadStdDev {
        /// Input name, or empty for the constructor.
        input: &'static str,
    },
    /// Invalid correlation matrix.
    BadCorrelation {
        /// Explanation.
        reason: &'static str,
    },
    /// No valid linear uncertainty exists.
    Unavailable(Unavailable),
    /// The nominal plain call failed.
    Plain(Error),
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(value) => value.fmt(f),
            Self::Plain(value) => value.fmt(f),
        }
    }
}
impl core::error::Error for UncertainError {}
impl From<Error> for UncertainError {
    fn from(value: Error) -> Self {
        Self::Plain(value)
    }
}
/// A propagated output and the full gradient in plain argument order.
/// # Examples
/// ```
/// use ricemath_dimensional::{mach_propagate};
/// let p = mach_propagate([6.0_f64, 3.0], [0.0, 0.0], None).unwrap();
/// assert_eq!(p.output.value, 2.0);
/// assert_eq!(p.gradient.len(), 2);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Nominal value, standard deviation and warning.
    pub output: Uncertain<T>,
    /// Partial derivatives, including those of exact inputs.
    pub gradient: [T; N],
}
fn check_std_dev<T: Float>(value: T, input: &'static str) -> Result<(), UncertainError> {
    if !value.is_finite() || value < T::ZERO {
        Err(UncertainError::BadStdDev { input })
    } else {
        Ok(())
    }
}
fn unavailable(reason: &'static str) -> UncertainError {
    UncertainError::Unavailable(Unavailable { reason })
}

// Powers are twice the mathematical exponents, allowing Froude's half powers.
// Scaling each factor avoids intermediate overflow, also for zero nominal inputs.
fn monomial<const N: usize>(values: [f64; N], powers: [i32; N], coefficient: f64) -> f64 {
    let mut mantissa = coefficient;
    let mut exponent = 0;
    for (value, power) in values.into_iter().zip(powers) {
        if power == 0 {
            continue;
        }
        if value == 0.0 && power > 0 {
            return 0.0;
        }
        let (fraction, binary) = libm::frexp(value);
        mantissa *= libm::pow(fraction.abs(), f64::from(power) / 2.0);
        if value < 0.0 && power % 4 != 0 {
            mantissa = -mantissa;
        }
        let (fraction, shift) = libm::frexp(mantissa);
        mantissa = fraction;
        exponent += binary * power + 2 * shift;
    }
    if exponent % 2 != 0 {
        mantissa *= libm::sqrt(2.0);
    }
    libm::ldexp(mantissa, exponent.div_euclid(2))
}

// Cholesky with a roundoff allowance accepts singular PSD matrices. A zero
// pivot requires a zero residual column; it never discards a linked input.
fn correlation_factor<T: Float, const N: usize>(
    matrix: Option<[[T; N]; N]>,
) -> Result<[[f64; N]; N], UncertainError> {
    let mut lower = [[0.0; N]; N];
    let bad = || UncertainError::BadCorrelation {
        reason: "must be finite, symmetric, unit diagonal and positive semidefinite",
    };
    let mut matrix64 = [[0.0; N]; N];
    for (i, row) in matrix64.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = if let Some(r) = &matrix {
                let value = *r.get(i).and_then(|row| row.get(j)).ok_or_else(bad)?;
                let transpose = *r.get(j).and_then(|row| row.get(i)).ok_or_else(bad)?;
                if !value.is_finite()
                    || value.abs() > T::ONE
                    || (i == j && value != T::ONE)
                    || value != transpose
                {
                    return Err(bad());
                }
                value.to_f64()
            } else if i == j {
                1.0
            } else {
                0.0
            };
        }
    }
    for (i, row) in matrix64.iter().enumerate() {
        for (j, value) in row.iter().enumerate().take(i + 1) {
            let left = lower.get(i).ok_or_else(bad)?;
            let right = lower.get(j).ok_or_else(bad)?;
            let mut residual = *value;
            for (a, b) in left.iter().zip(right).take(j) {
                residual -= a * b;
            }
            let pivot = *right.get(j).ok_or_else(bad)?;
            let entry = if i == j {
                if residual < -32.0 * f64::EPSILON {
                    return Err(bad());
                }
                libm::sqrt(residual.max(0.0))
            } else if pivot > 0.0 {
                residual / pivot
            } else {
                if residual.abs() > 32.0 * f64::EPSILON {
                    return Err(bad());
                }
                0.0
            };
            *lower
                .get_mut(i)
                .and_then(|row| row.get_mut(j))
                .ok_or_else(bad)? = entry;
        }
    }
    Ok(lower)
}

/// Internal shared product definition; input limits use P, N, F or Z (nonzero).
pub(crate) struct Product<const N: usize> {
    pub(crate) names: [&'static str; N],
    pub(crate) powers: [i32; N],
    pub(crate) limits: [char; N],
}
impl<const N: usize> Product<N> {
    pub(crate) fn evaluate<T: Float>(
        &self,
        value: T,
        values: [T; N],
        deviations: [T; N],
        correlation: Option<[[T; N]; N]>,
        full: bool,
    ) -> Result<Propagated<T, N>, UncertainError> {
        let lower = correlation_factor(correlation)?;
        let mut gradient = [T::ZERO; N];
        let mut weighted = [0.0; N];
        let mut warning = None;
        let wide = values.map(Float::to_f64);
        for (i, ((slope_out, weight), (&x, deviation))) in gradient
            .iter_mut()
            .zip(&mut weighted)
            .zip(wide.iter().zip(deviations))
            .enumerate()
        {
            let name = *self
                .names
                .get(i)
                .ok_or_else(|| unavailable("input layout"))?;
            let limit = *self
                .limits
                .get(i)
                .ok_or_else(|| unavailable("input layout"))?;
            check_std_dev(deviation, name)?;
            let u = deviation.to_f64();
            let close = u > 0.0 && x.abs() / 2.0 <= u;
            if close && limit == 'Z' {
                return Err(unavailable(
                    "dt: uncertainty crosses the excluded zero pole",
                ));
            }
            if warning.is_none() && close && limit != 'F' {
                warning = Some(Warning {
                    kind: WarningKind::NearLimit,
                    input: name,
                });
            }
            if !full && u == 0.0 {
                continue;
            }
            let mut powers = self.powers;
            let power = powers
                .get_mut(i)
                .ok_or_else(|| unavailable("input layout"))?;
            let coefficient = f64::from(*power) / 2.0;
            *power -= 2;
            let slope = monomial(wide, powers, coefficient);
            *slope_out = T::from_f64(slope);
            if !slope.is_finite() || (full && !slope_out.is_finite()) {
                return Err(unavailable(name));
            }
            *weight = slope * u;
            if !weight.is_finite() {
                return Err(unavailable("standard deviation exceeds the finite range"));
            }
        }
        let scale = weighted
            .iter()
            .fold(0.0_f64, |scale, value| scale.max(value.abs()));
        let mut projections = [0.0; N];
        for (row, weight) in lower.iter().zip(weighted) {
            for (projection, coefficient) in projections.iter_mut().zip(row) {
                if scale > 0.0 {
                    *projection += coefficient * (weight / scale);
                }
            }
        }
        let mut std_dev = 0.0;
        for projection in projections {
            std_dev = libm::hypot(std_dev, projection);
        }
        let std_dev = T::from_f64(std_dev * scale);
        if !std_dev.is_finite() {
            return Err(unavailable("standard deviation exceeds the finite range"));
        }
        Ok(Propagated {
            output: Uncertain {
                value,
                std_dev,
                warning,
            },
            gradient,
        })
    }
}

// Both entry points share one analytic definition while keeping plain calls intact.
macro_rules! uncertain_functions {
    ($plain:ident, $u:ident, $propagate:ident, $n:expr; $( $arg:ident: $power:expr, $limit:literal );+ ) => {
        /// Propagates independent input standard deviations through the plain formula.
        /// # Usage
        /// Supply one measured number per plain input, in the same coherent units.
        /// The nominal result has the plain call's bits. A two-sigma interval reaching
        /// a domain boundary returns a warning naming its first affected input.
        /// f32 uncertainty arithmetic uses f64 and rounds once at the end.
        /// # Errors
        /// Preserves plain errors; rejects invalid deviations and unavailable slopes.
        /// Crossing the Eckert zero-temperature-difference pole is unavailable.
        /// # Examples
        #[doc = concat!("```\nuse ricemath_dimensional::{", stringify!($u), ", uncertain::Measured};\n", $("let ", stringify!($arg), " = Measured::new(1.25_f64, 0.001)?;\n",)+ "let result = ", stringify!($u), "(", $(stringify!($arg), ","),+ ,")?;\nassert!(result.std_dev.is_finite());\n# Ok::<(), ricemath_dimensional::uncertain::UncertainError>(())\n```")]
        /// # See also
        #[doc = concat!("[`", stringify!($plain), "`], [`", stringify!($propagate), "`]")]
        pub fn $u<T: crate::Float>($( $arg: crate::uncertain::Measured<T> ),+) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
            let value = $plain($( $arg.value() ),+)?;
            let product = crate::uncertain::Product { names: [$(stringify!($arg)),+], powers: [$($power),+], limits: [$($limit),+] };
            Ok(product.evaluate(value, [$($arg.value()),+], [$($arg.std_dev()),+], None, false)?.output)
        }
        /// Propagates a covariance matrix and returns the full analytic gradient.
        /// # Usage
        /// Arrays follow the plain argument order. `None` means independent inputs.
        /// Correlations must be finite, symmetric, positive semidefinite with diagonal 1.
        /// The gradient includes exact inputs; f32 arithmetic is widened to f64.
        /// # Errors
        /// Preserves plain errors; rejects bad deviations, correlations and nonfinite slopes.
        /// Crossing an excluded pole is unavailable even if its nominal value is valid.
        /// # Examples
        #[doc = concat!("```\nuse ricemath_dimensional::", stringify!($propagate), ";\nlet result = ", stringify!($propagate), "([1.25_f64; ", stringify!($n), "], [0.001; ", stringify!($n), "], None)?;\nassert!(result.gradient.iter().all(|v| v.is_finite()));\n# Ok::<(), ricemath_dimensional::uncertain::UncertainError>(())\n```")]
        /// # See also
        #[doc = concat!("[`", stringify!($plain), "`], [`", stringify!($u), "`]")]
        pub fn $propagate<T: crate::Float>(values: [T; $n], std_dev: [T; $n], correlation: Option<[[T; $n]; $n]>) -> Result<crate::uncertain::Propagated<T, $n>, crate::uncertain::UncertainError> {
            let [$($arg),+] = values;
            let value = $plain($($arg),+)?;
            let product = crate::uncertain::Product { names: [$(stringify!($arg)),+], powers: [$($power),+], limits: [$($limit),+] };
            product.evaluate(value, values, std_dev, correlation, true)
        }
    };
}
pub(crate) use uncertain_functions;
