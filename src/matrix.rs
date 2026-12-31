//! The dimension matrix: its reduced row echelon form, its rank, and the dimension of a product
//! of powers.
//!
//! Status: implemented (seed). The model for the exact rows: the input rule of the variables,
//! the exact arithmetic, the docs and the tests.
//!
//! The dimension matrix of `n` variables has 7 rows (the base quantities, in the order of
//! [`Dimension::exponents`]) and `n` columns: column `j` is the dimension of variable `j`.
//!
//! Input rule of every function that takes `vars` (design point G6 of `PLAN.md`): `1 <= n <=`
//! [`MAX_VARIABLES`] and every exponent `e` has `|e| <=` [`MAX_EXPONENT`]; else
//! `Error::InvalidInput` with the name `vars`. With this rule every entry of every step of
//! the elimination is a quotient of two minors of at most 7 rows, so its numerator and
//! denominator are at most `(16 sqrt(7))^7 < 2^38` (Hadamard's bound) and the `i128` steps of
//! [`Fraction`] cannot overflow: the exact functions never give `Error::NoValue` from the
//! elimination.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/matrix.yaml` | `rank`, `product_dimension` | `exact.tsv rank`, `product_dimension` |

use crate::dimension::{BASE_COUNT, Dimension};
use crate::error::{Error, invalid, too_large};
use num_core::Fraction;

/// The largest number of variables of a dimension matrix (16).
///
/// # Examples
/// ```
/// use ricemath_dimensional::{rank, Dimension, MAX_VARIABLES};
/// let vars = [Dimension::LENGTH; MAX_VARIABLES];
/// assert_eq!(rank(&vars), Ok(1));
/// ```
pub const MAX_VARIABLES: usize = 16;

/// The largest magnitude of an exponent of a variable of a dimension matrix (16).
///
/// # Examples
/// ```
/// use ricemath_dimensional::{rank, Dimension, MAX_EXPONENT};
/// let dimension = Dimension::LENGTH.power(i64::from(MAX_EXPONENT))?;
/// assert_eq!(rank(&[dimension]), Ok(1));
/// # Ok::<(), ricemath_dimensional::Error>(())
/// ```
pub const MAX_EXPONENT: i32 = 16;

/// Checks the input rule of `vars`.
pub(crate) fn check_variables(vars: &[Dimension]) -> Result<(), Error> {
    if vars.is_empty() || vars.len() > MAX_VARIABLES {
        return Err(invalid("vars", "must hold 1 to 16 variables"));
    }
    if vars
        .iter()
        .flat_map(|d| d.exponents.iter())
        .any(|e| e.unsigned_abs() > MAX_EXPONENT.unsigned_abs())
    {
        return Err(invalid(
            "vars",
            "an exponent is larger than 16 in magnitude",
        ));
    }
    Ok(())
}

/// The reduced row echelon form of a dimension matrix, in exact rational arithmetic.
///
/// Gauss-Jordan elimination column by column: the pivot of a column is the first nonzero
/// entry at or below the current row; the pivot row is divided by the pivot; the column is
/// cleared in every other row. The result is unique: the pivot columns are the first
/// independent columns in index order, and the entries are exact.
///
/// # Examples
/// ```
/// use ricemath_dimensional::{Dimension, Echelon};
/// let form = Echelon::new(&[Dimension::LENGTH, Dimension::AREA, Dimension::TIME])?;
/// assert_eq!(form.rank(), 2);
/// assert_eq!(form.variables(), 3);
/// # Ok::<(), ricemath_dimensional::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Echelon {
    rows: [[Fraction; MAX_VARIABLES]; BASE_COUNT],
    pivots: [usize; BASE_COUNT],
    rank: usize,
    variables: usize,
}

impl Echelon {
    /// Builds a reduced table of measurement kinds. Use it to inspect which measurements add independent information.
    ///
    /// The reduced row echelon form of the dimension matrix of `vars`.
    ///
    /// # Usage
    ///
    /// Use it when you need the pivot columns or single entries of the reduced matrix.
    /// For only the rank, call [`rank`]. For integer relations between the variables, call
    /// [`crate::nullspace::nullspace_basis`].
    /// `vars` holds 1 to 16 dimensions; each base exponent is at most 16 in magnitude
    /// (`spec/matrix.yaml`). The columns are the variables in the order you give them.
    /// Common mistake: expecting a pivot at a variable that depends on earlier ones; the pivots
    /// are the first independent columns in index order.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`vars`) when `vars` is empty, holds more than 16 variables, or an
    /// exponent is larger than 16 in magnitude.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::{Dimension, Echelon};
    /// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
    /// let form = Echelon::new(&vars).unwrap();
    /// assert_eq!(form.rank(), 2);
    /// assert_eq!(form.variables(), 3);
    /// ```
    ///
    /// # See also
    ///
    /// - [`rank`]: only the rank, as a number.
    /// - [`crate::nullspace::nullspace_basis`]: integer exponent vectors from the same matrix.
    /// - [`crate::pi::pi_groups`]: dimensionless groups built from this form.
    ///
    /// # References
    /// Method: [docs/methods/matrix.md#echelonnew](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#echelonnew).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Read the result with [`crate::Echelon::rank`], [`crate::Echelon::pivots`] and [`crate::Echelon::entry`].
    /// Read about [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
    pub fn new(vars: &[Dimension]) -> Result<Self, Error> {
        check_variables(vars)?;
        let mut rows = [[Fraction::ZERO; MAX_VARIABLES]; BASE_COUNT];
        for (j, d) in vars.iter().enumerate() {
            for (row, &e) in rows.iter_mut().zip(&d.exponents) {
                if let Some(slot) = row.get_mut(j) {
                    *slot = Fraction::from_int(i128::from(e));
                }
            }
        }
        let mut out = Self {
            rows,
            pivots: [0; BASE_COUNT],
            rank: 0,
            variables: vars.len(),
        };
        for column in 0..vars.len() {
            if out.rank == BASE_COUNT {
                break;
            }
            out.eliminate(column)?;
        }
        Ok(out)
    }

    /// One step of the elimination at `column`.
    fn eliminate(&mut self, column: usize) -> Result<(), Error> {
        let r = self.rank;
        let Some(p) = (r..BASE_COUNT).find(|&i| !self.entry(i, column).is_zero()) else {
            return Ok(());
        };
        self.rows.swap(r, p);
        let (head, tail) = self.rows.split_at_mut(r);
        let Some((pivot_row, rest)) = tail.split_first_mut() else {
            return Err(too_large());
        };
        let pivot = pivot_row.get(column).copied().unwrap_or(Fraction::ONE);
        for v in pivot_row.iter_mut() {
            *v = crate::rational::div(*v, pivot)?;
        }
        for row in head.iter_mut().chain(rest.iter_mut()) {
            let f = row.get(column).copied().unwrap_or(Fraction::ZERO);
            if f.is_zero() {
                continue;
            }
            for (v, &p) in row.iter_mut().zip(pivot_row.iter()) {
                *v = crate::rational::sub_mul(*v, f, p)?;
            }
        }
        if let Some(slot) = self.pivots.get_mut(r) {
            *slot = column;
        }
        self.rank += 1;
        Ok(())
    }

    /// Counts the independent columns in a reduced table. Use it after you have built the table.
    ///
    /// The rank of the dimension matrix (the number of pivot columns).
    ///
    /// # Usage
    /// Read the number of independent dimensions after elimination.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::{Dimension, Echelon};
    /// let matrix = Echelon::new(&[Dimension::LENGTH, Dimension::AREA]).unwrap();
    /// assert_eq!(matrix.rank(), 1);
    /// ```
    ///
    /// # See also
    /// [`Self::variables`] counts all columns; [`Self::pivots`] identifies independent columns.
    ///
    /// # References
    /// Method: [docs/methods/matrix.md#echelon](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#echelon).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Subtract it from [`crate::Echelon::variables`] to find the number of independent groups.
    /// Read about [matrix rank](https://en.wikipedia.org/wiki/Rank_(linear_algebra)) on Wikipedia.
    #[must_use]
    pub const fn rank(&self) -> usize {
        self.rank
    }

    /// Counts all input measurements in a reduced table. Use it to know how many columns you can read.
    ///
    /// The number of variables `n` (the columns).
    ///
    /// # Usage
    /// Read the number of input variables, including dependent columns.
    ///
    /// # Examples
    /// ```
    /// use ricemath_dimensional::{Dimension, Echelon};
    /// let matrix = Echelon::new(&[Dimension::LENGTH, Dimension::AREA]).unwrap();
    /// assert_eq!(matrix.variables(), 2);
    /// ```
    ///
    /// # See also
    /// [`Self::rank`] counts independent columns; [`Self::new`] builds the matrix.
    ///
    /// # References
    /// Method: [docs/methods/matrix.md#echelon](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#echelon).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use this count to bound column positions passed to [`crate::Echelon::entry`].
    /// Read about [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) on Wikipedia.
    #[must_use]
    pub const fn variables(&self) -> usize {
        self.variables
    }

    /// Shows which input measurements supply independent information. Use their positions to choose repeating variables.
    ///
    /// The pivot columns in increasing order (`rank` values): the first independent
    /// variables in index order.
    ///
    /// # Usage
    ///
    /// Use it to learn which variables can be the repeating set of a Buckingham analysis. For a
    /// ready choice with checks, call [`crate::pi::default_repeating`]. The slice has
    /// [`Echelon::rank`] values, each less than [`Echelon::variables`]. The call cannot fail.
    /// Common mistake: reading the values as base quantities; they are indices of variables.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::{Dimension, Echelon};
    /// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
    /// let form = Echelon::new(&vars).unwrap();
    /// assert_eq!(form.pivots(), &[0, 2]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`crate::pi::default_repeating`]: the same indices, copied to a caller slice.
    /// - [`Echelon::rank`]: the count of pivots.
    /// - [`Echelon::entry`]: the values of the reduced matrix.
    ///
    /// # References
    /// Method: [docs/methods/matrix.md#echelon](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#echelon).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::pi::default_repeating`] to copy these positions into a caller-supplied output list.
    /// Read about [pivot](https://en.wikipedia.org/wiki/Pivot_element) on Wikipedia.
    #[must_use]
    pub fn pivots(&self) -> &[usize] {
        self.pivots.get(..self.rank).unwrap_or(&[])
    }

    /// Reads one exact value from a reduced table. Use it to inspect a relationship between measurements.
    ///
    /// The entry at `row` (0 to 6) and `column` (0 to `n - 1`); 0 outside the matrix.
    ///
    /// # Usage
    ///
    /// Use it to read one exact value of the reduced matrix. `row` is a base quantity row
    /// (0 to 6, the order of [`Dimension::exponents`]); `column` is a variable index. For the
    /// whole set of pivots, call [`Echelon::pivots`].
    /// An index outside the matrix gives 0, not an error; check your indices yourself.
    /// Common mistake: swapping `row` and `column`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dimensional::{Dimension, Echelon, Fraction};
    /// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
    /// let form = Echelon::new(&vars).unwrap();
    /// assert_eq!(form.entry(0, 1), Fraction::new(1, 2).unwrap());
    /// assert_eq!(form.entry(9, 9), Fraction::ZERO);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Echelon::pivots`]: which columns hold the leading 1 of each row.
    /// - [`Echelon::new`]: builds the matrix this reads.
    ///
    /// # References
    /// Method: [docs/methods/matrix.md#echelon](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#echelon).
    /// Sources: no outside source (a definition of this library). Status: complete.
    ///
    /// # How it fits
    /// Use [`crate::Echelon::variables`] for the active width and [`crate::Fraction::numer`] to inspect the result.
    /// Read about [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) on Wikipedia.
    #[must_use]
    pub fn entry(&self, row: usize, column: usize) -> Fraction {
        self.rows
            .get(row)
            .and_then(|r| r.get(column))
            .copied()
            .unwrap_or(Fraction::ZERO)
    }
}

/// Counts the independent measurement kinds in a list. Use it to find how many combinations can have their units cancel.
///
/// The rank of the dimension matrix of `vars`: the number of independent dimensions. A
/// complete set of dimensionless groups has `vars.len() - rank` members (Buckingham's
/// theorem).
///
/// # Usage
///
/// Use it to count the dimensionless groups of a problem before you build them. For the
/// groups themselves, call [`crate::pi::pi_groups`]. `vars` holds 1 to 16 dimensions with
/// each exponent at most 16 in magnitude (`spec/matrix.yaml`). The result is exact.
/// Common mistake: passing one dimension per quantity twice, or a dimensionless constant that
/// adds no information; the rank counts independent columns only.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`vars`) when `vars` breaks the input rule of the module.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::Dimension;
/// use ricemath_dimensional::matrix::rank;
/// // Drag on a sphere: force, diameter, speed, density, dynamic viscosity.
/// let vars = [
/// Dimension::FORCE,
/// Dimension::LENGTH,
/// Dimension::SPEED,
/// Dimension::DENSITY,
/// Dimension::DYNAMIC_VISCOSITY,
/// ];
/// assert_eq!(rank(&vars), Ok(3)); // 5 - 3 = 2 groups
/// ```
///
/// # See also
///
/// - [`Echelon::new`]: the full reduced matrix, of which this is the rank.
/// - [`crate::nullspace::nullspace_basis`]: the relations among the variables.
/// - [`crate::pi::pi_groups`]: the groups, `vars.len() - rank` of them.
///
/// # References
/// Method: [docs/methods/matrix.md#rank](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#rank).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::Echelon::new`] instead when you also need to inspect the reduced entries.
/// Read about [Gauss–Jordan reduction](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
pub fn rank(vars: &[Dimension]) -> Result<usize, Error> {
    Echelon::new(vars).map(|e| e.rank())
}

/// Finds which units remain in a product of powered quantities. Use it to check whether a proposed combination has no units.
///
/// The dimension of the product `prod vars[j]^exponents[j]`: exponent `i` of the result is
/// `sum_j exponents[j] * vars[j].exponents[i]`, summed exactly in `i128`.
///
/// # Usage
///
/// Use it to check that a candidate group is dimensionless, or to find the dimension of a
/// derived quantity. `exponents` holds one integer power per variable, in the order of `vars`.
/// For rational powers, take them from [`crate::pi::pi_groups`] and scale to integers.
/// Common mistake: a wrong sign on a power, such as a viscosity that should be divided.
/// Compare the result with [`Dimension::DIMENSIONLESS`].
///
/// # Errors
///
/// [`Error::InvalidInput`] (`vars`) when `vars` breaks the input rule of the module,
/// (`exponents`) when `exponents.len() != vars.len()`; [`Error::NoValue`] when an exponent of
/// the result leaves `i32`.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::Dimension;
/// use ricemath_dimensional::matrix::product_dimension;
/// // Reynolds number: density, speed, length, dynamic viscosity^-1.
/// let vars = [
/// Dimension::DENSITY,
/// Dimension::SPEED,
/// Dimension::LENGTH,
/// Dimension::DYNAMIC_VISCOSITY,
/// ];
/// assert_eq!(product_dimension(&vars, &[1, 1, 1, -1]), Ok(Dimension::DIMENSIONLESS));
/// ```
///
/// # See also
///
/// - [`crate::nullspace::nullspace_basis`]: finds integer powers that give a dimensionless product.
/// - [`crate::pi::pi_groups`]: the same with exact rational powers.
/// - [`rank`]: how many independent products exist.
///
/// # References
/// Method: [docs/methods/matrix.md#product_dimension](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/matrix.md#product_dimension).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Apply [`crate::Dimension::is_dimensionless`] to test whether the resulting units cancel.
/// Read about [exponent rules](https://en.wikipedia.org/wiki/Exponentiation) on Wikipedia.
pub fn product_dimension(vars: &[Dimension], exponents: &[i64]) -> Result<Dimension, Error> {
    check_variables(vars)?;
    if exponents.len() != vars.len() {
        return Err(invalid("exponents", "must have one exponent per variable"));
    }
    let mut out = Dimension::DIMENSIONLESS;
    for (i, slot) in out.exponents.iter_mut().enumerate() {
        let mut sum: i128 = 0;
        for (d, &k) in vars.iter().zip(exponents) {
            let e = d.exponents.get(i).copied().unwrap_or(0);
            sum += i128::from(k) * i128::from(e);
        }
        *slot = i32::try_from(sum).map_err(|_| too_large())?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Echelon, product_dimension, rank};
    use crate::Error;
    use crate::dimension::Dimension;
    use num_core::Fraction;

    #[test]
    fn echelon_of_the_pendulum() {
        // Period, length, mass, acceleration of gravity.
        let vars = [
            Dimension::TIME,
            Dimension::LENGTH,
            Dimension::MASS,
            Dimension::ACCELERATION,
        ];
        let e = Echelon::new(&vars).unwrap();
        assert_eq!((e.rank(), e.variables()), (3, 4));
        assert_eq!(e.pivots(), &[0, 1, 2]);
        // Column 3 (g = L T^-2) is 1 * L - 2 * T in the pivot variables.
        assert_eq!(e.entry(0, 3), Fraction::from_int(-2));
        assert_eq!(e.entry(1, 3), Fraction::ONE);
        assert_eq!(e.entry(2, 3), Fraction::ZERO);
        assert_eq!(e.entry(9, 0), Fraction::ZERO);
    }

    #[test]
    fn input_rule() {
        let name = |r: Result<usize, Error>| match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "none",
        };
        assert_eq!(name(rank(&[])), "vars");
        assert_eq!(name(rank(&[Dimension::LENGTH; 17])), "vars");
        assert_eq!(rank(&[Dimension::LENGTH; 16]), Ok(1));
        assert_eq!(name(rank(&[Dimension::new(0, 17, 0, 0, 0, 0, 0)])), "vars");
        assert_eq!(rank(&[Dimension::new(16, -16, 0, 0, 0, 0, 0)]), Ok(1));
        assert_eq!(rank(&[Dimension::DIMENSIONLESS; 3]), Ok(0));
    }

    #[test]
    fn products() {
        let vars = [Dimension::LENGTH, Dimension::TIME];
        assert_eq!(product_dimension(&vars, &[1, -1]), Ok(Dimension::SPEED));
        assert!(matches!(
            product_dimension(&vars, &[1]),
            Err(Error::InvalidInput {
                name: "exponents",
                ..
            })
        ));
        assert!(matches!(
            product_dimension(&vars, &[1 << 40, 0]),
            Err(Error::NoValue { .. })
        ));
    }
}
