//! The dimension of a quantity: the exponents of the seven base quantities of the SI.
//!
//! Design point G2 (`PLAN.md`). The order of the exponents is fixed: mass `M`, length `L`,
//! time `T`, electric current `I`, thermodynamic temperature `Θ`, amount of substance `N`,
//! luminous intensity `J`. The exponents are integers (`i32`); the operations are checked and
//! give [`Error::NoValue`] when an exponent leaves `i32`.

use crate::error::{Error, too_large};

/// The number of base quantities (7).
///
/// # Examples
/// ```
/// use ricemath_dimensional::{BASE_COUNT, Dimension};
/// assert_eq!(Dimension::LENGTH.exponents.len(), BASE_COUNT);
/// ```
pub const BASE_COUNT: usize = 7;

/// The symbols of the base quantities, in the order of the exponents.
///
/// # Examples
/// ```
/// use ricemath_dimensional::{BASE_SYMBOLS, BASE_COUNT};
/// assert_eq!(BASE_SYMBOLS.len(), BASE_COUNT);
/// assert_eq!(BASE_SYMBOLS[4], "Θ");
/// ```
pub const BASE_SYMBOLS: [&str; BASE_COUNT] = ["M", "L", "T", "I", "Θ", "N", "J"];

/// The dimension of a quantity: `M^e0 L^e1 T^e2 I^e3 Θ^e4 N^e5 J^e6`.
///
/// # Examples
/// ```
/// use ricemath_dimensional::Dimension;
/// let speed = Dimension::LENGTH.quotient(Dimension::TIME)?;
/// assert_eq!(speed, Dimension::SPEED);
/// # Ok::<(), ricemath_dimensional::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Dimension {
    /// The exponents of `M, L, T, I, Θ, N, J`, in this order.
    pub exponents: [i32; BASE_COUNT],
}

impl Dimension {
    /// The dimension of a pure number.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::DIMENSIONLESS.exponents, [0, 0, 0, 0, 0, 0, 0]);
    /// ```
    pub const DIMENSIONLESS: Self = Self::new(0, 0, 0, 0, 0, 0, 0);
    /// Mass, `M`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::MASS.exponents, [1, 0, 0, 0, 0, 0, 0]);
    /// ```
    pub const MASS: Self = Self::new(1, 0, 0, 0, 0, 0, 0);
    /// Length, `L`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::LENGTH.exponents, [0, 1, 0, 0, 0, 0, 0]);
    /// ```
    pub const LENGTH: Self = Self::new(0, 1, 0, 0, 0, 0, 0);
    /// Time, `T`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::TIME.exponents, [0, 0, 1, 0, 0, 0, 0]);
    /// ```
    pub const TIME: Self = Self::new(0, 0, 1, 0, 0, 0, 0);
    /// Electric current, `I`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::CURRENT.exponents, [0, 0, 0, 1, 0, 0, 0]);
    /// ```
    pub const CURRENT: Self = Self::new(0, 0, 0, 1, 0, 0, 0);
    /// Thermodynamic temperature (and a temperature difference), `Θ`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::TEMPERATURE.exponents, [0, 0, 0, 0, 1, 0, 0]);
    /// ```
    pub const TEMPERATURE: Self = Self::new(0, 0, 0, 0, 1, 0, 0);
    /// Amount of substance, `N`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::AMOUNT.exponents, [0, 0, 0, 0, 0, 1, 0]);
    /// ```
    pub const AMOUNT: Self = Self::new(0, 0, 0, 0, 0, 1, 0);
    /// Luminous intensity, `J`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::LUMINOUS_INTENSITY.exponents, [0, 0, 0, 0, 0, 0, 1]);
    /// ```
    pub const LUMINOUS_INTENSITY: Self = Self::new(0, 0, 0, 0, 0, 0, 1);
    /// Area, `L^2`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::AREA.exponents, [0, 2, 0, 0, 0, 0, 0]);
    /// ```
    pub const AREA: Self = Self::new(0, 2, 0, 0, 0, 0, 0);
    /// Volume, `L^3`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::VOLUME.exponents, [0, 3, 0, 0, 0, 0, 0]);
    /// ```
    pub const VOLUME: Self = Self::new(0, 3, 0, 0, 0, 0, 0);
    /// Frequency, `T^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::FREQUENCY.exponents, [0, 0, -1, 0, 0, 0, 0]);
    /// ```
    pub const FREQUENCY: Self = Self::new(0, 0, -1, 0, 0, 0, 0);
    /// Speed (and a mass transfer coefficient), `L T^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::SPEED.exponents, [0, 1, -1, 0, 0, 0, 0]);
    /// ```
    pub const SPEED: Self = Self::new(0, 1, -1, 0, 0, 0, 0);
    /// Acceleration, `L T^-2`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::ACCELERATION.exponents, [0, 1, -2, 0, 0, 0, 0]);
    /// ```
    pub const ACCELERATION: Self = Self::new(0, 1, -2, 0, 0, 0, 0);
    /// Force, `M L T^-2`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::FORCE.exponents, [1, 1, -2, 0, 0, 0, 0]);
    /// ```
    pub const FORCE: Self = Self::new(1, 1, -2, 0, 0, 0, 0);
    /// Pressure and stress, `M L^-1 T^-2`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::PRESSURE.exponents, [1, -1, -2, 0, 0, 0, 0]);
    /// ```
    pub const PRESSURE: Self = Self::new(1, -1, -2, 0, 0, 0, 0);
    /// Energy, `M L^2 T^-2`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::ENERGY.exponents, [1, 2, -2, 0, 0, 0, 0]);
    /// ```
    pub const ENERGY: Self = Self::new(1, 2, -2, 0, 0, 0, 0);
    /// Power, `M L^2 T^-3`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::POWER.exponents, [1, 2, -3, 0, 0, 0, 0]);
    /// ```
    pub const POWER: Self = Self::new(1, 2, -3, 0, 0, 0, 0);
    /// Density, `M L^-3`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::DENSITY.exponents, [1, -3, 0, 0, 0, 0, 0]);
    /// ```
    pub const DENSITY: Self = Self::new(1, -3, 0, 0, 0, 0, 0);
    /// Dynamic viscosity, `M L^-1 T^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::DYNAMIC_VISCOSITY.exponents, [1, -1, -1, 0, 0, 0, 0]);
    /// ```
    pub const DYNAMIC_VISCOSITY: Self = Self::new(1, -1, -1, 0, 0, 0, 0);
    /// Kinematic viscosity and every diffusivity, `L^2 T^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::DIFFUSIVITY.exponents, [0, 2, -1, 0, 0, 0, 0]);
    /// ```
    pub const DIFFUSIVITY: Self = Self::new(0, 2, -1, 0, 0, 0, 0);
    /// Surface tension, `M T^-2`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::SURFACE_TENSION.exponents, [1, 0, -2, 0, 0, 0, 0]);
    /// ```
    pub const SURFACE_TENSION: Self = Self::new(1, 0, -2, 0, 0, 0, 0);
    /// Specific heat capacity, `L^2 T^-2 Θ^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::SPECIFIC_HEAT.exponents, [0, 2, -2, 0, -1, 0, 0]);
    /// ```
    pub const SPECIFIC_HEAT: Self = Self::new(0, 2, -2, 0, -1, 0, 0);
    /// Thermal conductivity, `M L T^-3 Θ^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::THERMAL_CONDUCTIVITY.exponents, [1, 1, -3, 0, -1, 0, 0]);
    /// ```
    pub const THERMAL_CONDUCTIVITY: Self = Self::new(1, 1, -3, 0, -1, 0, 0);
    /// Heat transfer coefficient, `M T^-3 Θ^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::HEAT_TRANSFER_COEFFICIENT.exponents, [1, 0, -3, 0, -1, 0, 0]);
    /// ```
    pub const HEAT_TRANSFER_COEFFICIENT: Self = Self::new(1, 0, -3, 0, -1, 0, 0);
    /// Volumetric thermal expansion coefficient, `Θ^-1`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::EXPANSION_COEFFICIENT.exponents, [0, 0, 0, 0, -1, 0, 0]);
    /// ```
    pub const EXPANSION_COEFFICIENT: Self = Self::new(0, 0, 0, 0, -1, 0, 0);

    /// Records which kinds of measurement a quantity contains. Use it to describe a quantity before you combine it with others.
    ///
    /// The dimension `M^m L^l T^t I^i Θ^theta N^n J^j`.
    ///
    /// # Usage
    /// Construct a dimension from integer exponents in the order mass, length, time,
    /// current, temperature, amount, luminous intensity. Every `i32` value is valid.
    /// These are dimensionless exponents, not measured quantities or unit scales.
    /// Use [`Self::product`] to combine existing dimensions; this constructor does not
    /// apply the narrower exponent limits of matrix algorithms.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::new(0, 1, -1, 0, 0, 0, 0), Dimension::SPEED);
    /// ```
    ///
    /// # See also
    /// [`Self::product`] adds exponents; [`Self::power`] multiplies exponents by an integer.
    ///
    /// # References
    /// Method: [docs/methods/dimension.md#dimensionnew](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/dimension.md#dimensionnew).
    /// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
    ///
    /// # How it fits
    /// Pass the result to [`crate::Dimension::product`] to combine kinds or [`crate::notation::format_dimension`] to display them.
    /// Read about [exponent rules](https://en.wikipedia.org/wiki/Exponentiation) on Wikipedia.
    #[must_use]
    pub const fn new(m: i32, l: i32, t: i32, i: i32, theta: i32, n: i32, j: i32) -> Self {
        Self {
            exponents: [m, l, t, i, theta, n, j],
        }
    }

    /// Checks whether all measurement kinds cancel. Use it to check the dimension of a ratio or product.
    ///
    /// True when every exponent is 0.
    ///
    /// # Usage
    /// Check whether a dimension has no base-quantity powers; all `i32` exponents
    /// are accepted. Use [`Self::quotient`] first to compare two dimensions as a ratio.
    /// This checks dimensions only: it does not check a numerical value or convert units.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert!(Dimension::DIMENSIONLESS.is_dimensionless());
    /// assert!(!Dimension::LENGTH.is_dimensionless());
    /// ```
    ///
    /// # See also
    /// [`Self::quotient`] forms a ratio's dimension; [`Self::power`] scales exponents.
    ///
    /// # References
    /// Method: [docs/methods/dimension.md#dimensionis_dimensionless](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/dimension.md#dimensionis_dimensionless).
    /// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
    ///
    /// # How it fits
    /// Use it on the output of [`crate::matrix::product_dimension`] to check whole-number group powers.
    /// Read about [exponents](https://en.wikipedia.org/wiki/Exponentiation) on Wikipedia.
    #[must_use]
    pub fn is_dimensionless(self) -> bool {
        self.exponents.iter().all(|&e| e == 0)
    }

    /// Applies `f` to each pair of exponents, checked.
    fn zip_with(self, other: Self, f: impl Fn(i32, i32) -> Option<i32>) -> Result<Self, Error> {
        let mut out = Self::DIMENSIONLESS;
        for ((o, &a), &b) in out
            .exponents
            .iter_mut()
            .zip(&self.exponents)
            .zip(&other.exponents)
        {
            *o = f(a, b).ok_or_else(too_large)?;
        }
        Ok(out)
    }

    /// Finds the kind of measurement you get when you multiply two quantities. Use it to check the units of a calculation.
    ///
    /// The dimension of the product of two quantities (the exponents add).
    ///
    /// # Usage
    /// Combine two dimensions by adding corresponding integer exponents.
    /// Both operands accept the full `i32` range; they encode powers, not unit scales.
    /// Use [`Self::quotient`] for division; multiplying dimensions does not multiply
    /// measured values or convert their units.
    ///
    /// # Errors
    /// [`Error::NoValue`] when a pairwise sum is outside `i32` range.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::SPEED.product(Dimension::TIME)?, Dimension::LENGTH);
    /// # Ok::<(), ricemath_dimensional::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::quotient`] subtracts exponents; [`Self::power`] repeats a product.
    ///
    /// # References
    /// Method: [docs/methods/dimension.md#dimensionproduct](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/dimension.md#dimensionproduct).
    /// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Dimension::quotient`] for division or [`crate::matrix::product_dimension`] for a list of powered quantities.
    /// Read about [product rule for powers](https://en.wikipedia.org/wiki/Exponentiation) on Wikipedia.
    pub fn product(self, other: Self) -> Result<Self, Error> {
        self.zip_with(other, i32::checked_add)
    }

    /// Finds the kind of measurement you get when you divide two quantities. Use it to check the units of a calculation.
    ///
    /// The dimension of the quotient `self / other` (the exponents subtract).
    ///
    /// # Usage
    /// Divide dimensions by subtracting the exponents of `other` from `self`.
    /// Both operands accept the full `i32` range; exponents have no measurement units.
    /// Order matters: reversing operands gives the inverse dimension.
    /// Use [`Self::product`] for multiplication; no numerical values are divided.
    ///
    /// # Errors
    /// [`Error::NoValue`] when a pairwise difference is outside `i32` range.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::LENGTH.quotient(Dimension::TIME)?, Dimension::SPEED);
    /// # Ok::<(), ricemath_dimensional::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::product`] adds exponents; [`Self::is_dimensionless`] checks a resulting ratio.
    ///
    /// # References
    /// Method: [docs/methods/dimension.md#dimensionquotient](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/dimension.md#dimensionquotient).
    /// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Dimension::product`] for multiplication and [`crate::Dimension::is_dimensionless`] to test cancellation.
    /// Read about [quotient rule for powers](https://en.wikipedia.org/wiki/Exponentiation) on Wikipedia.
    pub fn quotient(self, other: Self) -> Result<Self, Error> {
        self.zip_with(other, i32::checked_sub)
    }

    /// Finds the kind of measurement you get when you raise a quantity to a whole-number power. Use it for squares, cubes or inverse quantities.
    ///
    /// The dimension of the power `self^k` (the exponents times `k`).
    ///
    /// # Usage
    /// Raise a dimension to an integer power; all exponents and `k` accept `i32` values.
    /// Exponents and `k` are dimensionless integers, not measured quantities.
    /// Negative `k` gives an inverse power; zero gives the dimensionless result.
    /// Fractional powers are not supported; use [`Self::product`] for two different dimensions.
    ///
    /// # Errors
    /// [`Error::NoValue`] when an exponent multiplied by `k` is outside `i32` range.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::Dimension;
    /// assert_eq!(Dimension::LENGTH.power(3)?, Dimension::VOLUME);
    /// # Ok::<(), ricemath_dimensional::Error>(())
    /// ```
    ///
    /// # See also
    /// [`Self::product`] combines two dimensions; [`Self::quotient`] divides them.
    ///
    /// # References
    /// Method: [docs/methods/dimension.md#dimensionpower](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/dimension.md#dimensionpower).
    /// Sources: `SI Brochure (the seven base quantity symbols) (BIPM, unknown)`: not read by the authors. Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::matrix::product_dimension`] when several dimensions each need a different power.
    /// Read about [power rule](https://en.wikipedia.org/wiki/Exponentiation) on Wikipedia.
    pub fn power(self, k: i32) -> Result<Self, Error> {
        self.zip_with(Self::DIMENSIONLESS, |a, _| a.checked_mul(k))
    }
}

#[cfg(test)]
mod tests {
    use super::{BASE_SYMBOLS, Dimension};

    #[test]
    fn derived_dimensions() {
        let d = Dimension::DENSITY;
        let re = d
            .product(Dimension::SPEED)
            .and_then(|x| x.product(Dimension::LENGTH))
            .and_then(|x| x.quotient(Dimension::DYNAMIC_VISCOSITY));
        assert_eq!(re, Ok(Dimension::DIMENSIONLESS));
        assert!(Dimension::DIMENSIONLESS.is_dimensionless());
        assert!(!Dimension::FORCE.is_dimensionless());
        assert_eq!(
            Dimension::FORCE.quotient(Dimension::AREA),
            Ok(Dimension::PRESSURE)
        );
        assert_eq!(Dimension::LENGTH.power(3), Ok(Dimension::VOLUME));
        assert_eq!(
            Dimension::ENERGY.quotient(Dimension::TIME),
            Ok(Dimension::POWER)
        );
        assert_eq!(BASE_SYMBOLS.len(), 7);
        assert_eq!(Dimension::default(), Dimension::DIMENSIONLESS);
    }

    #[test]
    fn checked_exponents() {
        let big = Dimension::new(i32::MAX, 0, 0, 0, 0, 0, 0);
        assert!(big.product(Dimension::MASS).is_err());
        assert!(
            Dimension::new(i32::MIN, 0, 0, 0, 0, 0, 0)
                .quotient(Dimension::MASS)
                .is_err()
        );
        assert!(Dimension::LENGTH.power(i32::MIN).is_ok());
        assert!(Dimension::AREA.power(i32::MAX).is_err());
        assert_eq!(
            Dimension::new(1, 2, 3, 4, 5, 6, 7).exponents,
            [1, 2, 3, 4, 5, 6, 7]
        );
    }
}
