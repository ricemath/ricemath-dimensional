//! A basis of the dimensionless groups: the integer nullspace of the dimension matrix.
//!
//! Status: implemented. Row `NULLSPACE-BASIS` writes this module and its test file
//! `tests/nullspace.rs`, and sets `status: implemented` in `spec/nullspace.yaml`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn nullspace_basis(vars: &[Dimension], out: &mut [[i64; MAX_VARIABLES]])
//!     -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/nullspace.yaml` | `nullspace_basis` | `exact.tsv nullspace_basis` |
//!
//! Result: `k = vars.len() - rank` vectors in `out[0..k]`; vector `g` holds the exponents of
//! the variables (entries `0..n`; entries `n..16` are 0) of one dimensionless group
//! `prod vars[j]^out[g][j]`. Returns `k`. The rows of `out` from `k` on are not changed.
//!
//! Input rules (checked first, in this order): `crate::matrix::check_variables(vars)` (name
//! `vars`); then `out.len() >= k` (name `out`, "must hold `vars.len() - rank` vectors").
//!
//! Method (the result is unique, so the fixtures compare it exactly):
//!
//! ```text
//! 1. e = crate::matrix::Echelon::new(vars)?; r = e.rank(); k = n - r.
//! 2. For each free column j (a column that is not in e.pivots()) in increasing order:
//!    v[j] = 1; v[pivots[i]] = -e.entry(i, j) for i in 0..r; every other entry 0
//!    (exact Fraction values).
//! 3. Multiply v by the least common multiple of the denominators of its entries, then
//!    divide by the greatest common divisor of the (integer) entries. The entry v[j] stays
//!    greater than 0. Write the integers in the next row of out.
//! ```
//!
//! The entries fit in `i64` (the bound of `crate::matrix`); an entry that does not fit is
//! `Error::NoValue` all the same (checked arithmetic, no `as` cast).

use crate::dimension::Dimension;
use crate::error::{Error, invalid, too_large};
use crate::matrix::{Echelon, MAX_VARIABLES, check_variables};
use num_core::Fraction;

/// Finds independent ways to combine measurements so their units cancel. Use it when you need whole-number powers.
///
/// A basis of the dimensionless groups of `vars`: one primitive integer exponent vector
/// for each free column of the reduced row echelon form.
///
/// `k = vars.len() - rank` vectors are written in `out[0..k]`. Vector `g` holds the
/// exponents of the variables in entries `0..n` (entries `n..`[`MAX_VARIABLES`] are 0) of
/// one dimensionless group `prod vars[j]^out[g][j]`. The rows of `out` from `k` on are not
/// changed.
///
/// For each free column `j` in increasing order, `v[j] = 1` and `v[pivots[i]] = -R[i][j]`
/// (every other entry is 0). That rational vector is multiplied by the least common
/// multiple of the denominators of its entries, then divided by the greatest common divisor
/// of the integers. The free entry stays greater than 0.
///
/// # Usage
///
/// Use it to find integer powers `k` with `prod vars[j]^k[j]` dimensionless. For exact
/// rational groups with a repeating set you choose, call [`crate::pi::pi_groups`].
/// `vars` holds 1 to 16 dimensions, each exponent at most 16 in magnitude. `out` needs
/// `vars.len() - rank` rows; call [`crate::matrix::rank`] first to size it.
/// Common mistake: reading `out` rows beyond the returned count; they are not written.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`vars`) when `vars` breaks the input rule of [`crate::matrix`]
/// (1 to 16 variables, each exponent at most 16 in magnitude); (`out`) when `out` holds
/// fewer than `vars.len() - rank` vectors. [`Error::NoValue`] when an entry does not fit in
/// `i64`.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::Dimension;
/// use ricemath_dimensional::matrix::MAX_VARIABLES;
/// use ricemath_dimensional::nullspace::nullspace_basis;
/// // Period, length, mass and the acceleration of gravity: T^2 * L^-1 * g.
/// let vars = [
/// Dimension::TIME,
/// Dimension::LENGTH,
/// Dimension::MASS,
/// Dimension::ACCELERATION,
/// ];
/// let mut out = [[0_i64; MAX_VARIABLES]; 4];
/// assert_eq!(nullspace_basis(&vars, &mut out), Ok(1));
/// assert_eq!([out[0][0], out[0][1], out[0][2], out[0][3]], [2, -1, 0, 1]);
/// ```
///
/// # See also
///
/// - [`crate::pi::pi_groups`]: groups with exact rational exponents for a chosen repeating set.
/// - [`crate::matrix::rank`]: the count of rows to expect is `vars.len() - rank`.
/// - [`crate::matrix::product_dimension`]: checks a vector from this basis.
///
/// # References
/// Method: [docs/methods/nullspace.md#nullspace_basis](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/nullspace.md#nullspace_basis).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: open gap: null space from the echelon form; no source was read.
///
/// # How it fits
/// Use [`crate::matrix::product_dimension`] to check a row, or [`crate::pi::pi_groups`] for rational powers tied to chosen repeating variables.
/// Read about [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
pub fn nullspace_basis(
    vars: &[Dimension],
    out: &mut [[i64; MAX_VARIABLES]],
) -> Result<usize, Error> {
    check_variables(vars)?;
    let echelon = Echelon::new(vars)?;
    let width = echelon.variables();
    let count = width - echelon.rank();
    if out.len() < count {
        return Err(invalid("out", "must hold vars.len() - rank vectors"));
    }
    let mut written = 0_usize;
    for column in 0..width {
        if echelon.pivots().contains(&column) {
            continue;
        }
        let vector = primitive_for_column(&echelon, column, width)?;
        let Some(row) = out.get_mut(written) else {
            return Err(too_large());
        };
        *row = vector;
        written += 1;
    }
    Ok(count)
}

/// The primitive integer vector of free column `free` (entries `width..` are 0).
fn primitive_for_column(
    echelon: &Echelon,
    free: usize,
    width: usize,
) -> Result<[i64; MAX_VARIABLES], Error> {
    let mut values = [Fraction::ZERO; MAX_VARIABLES];
    if let Some(slot) = values.get_mut(free) {
        *slot = Fraction::ONE;
    }
    for (row, &pivot) in echelon.pivots().iter().enumerate() {
        let against = crate::rational::neg(echelon.entry(row, free))?;
        if let Some(slot) = values.get_mut(pivot) {
            *slot = against;
        }
    }
    primitive_integers(&values, width)
}

/// `values[..width]` times the lcm of the denominators, divided by the gcd of the entries.
fn primitive_integers(
    values: &[Fraction; MAX_VARIABLES],
    width: usize,
) -> Result<[i64; MAX_VARIABLES], Error> {
    let multiple = values.iter().take(width).try_fold(1_i64, |acc, value| {
        checked_lcm(acc, crate::rational::denom64(*value)?)
    })?;
    let mut ints = [0_i64; MAX_VARIABLES];
    for (slot, value) in ints.iter_mut().zip(values).take(width) {
        let factor = multiple
            .checked_div(crate::rational::denom64(*value)?)
            .ok_or_else(too_large)?;
        *slot = crate::rational::numer64(*value)?
            .checked_mul(factor)
            .ok_or_else(too_large)?;
    }
    let divisor = ints
        .iter()
        .take(width)
        .copied()
        .try_fold(0_i64, checked_gcd)?;
    if divisor == 0 {
        return Err(too_large());
    }
    for slot in ints.iter_mut().take(width) {
        *slot = slot.checked_div(divisor).ok_or_else(too_large)?;
    }
    Ok(ints)
}

/// The greatest common divisor of `|a|` and `|b|` (0 when both are 0).
fn checked_gcd(a: i64, b: i64) -> Result<i64, Error> {
    let mut x = a.checked_abs().ok_or_else(too_large)?;
    let mut y = b.checked_abs().ok_or_else(too_large)?;
    while y != 0 {
        let remainder = x.checked_rem(y).ok_or_else(too_large)?;
        x = y;
        y = remainder;
    }
    Ok(x)
}

/// The least common multiple of `|a|` and `|b|`, or 0 when either is 0.
fn checked_lcm(a: i64, b: i64) -> Result<i64, Error> {
    if a == 0 || b == 0 {
        return Ok(0);
    }
    let divisor = checked_gcd(a, b)?;
    let left = a.checked_abs().ok_or_else(too_large)?;
    let right = b.checked_abs().ok_or_else(too_large)?;
    left.checked_div(divisor)
        .and_then(|quot| quot.checked_mul(right))
        .ok_or_else(too_large)
}

#[cfg(test)]
mod tests {
    use super::{checked_gcd, checked_lcm};

    #[test]
    fn gcd_and_lcm_use_checked_arithmetic() {
        assert_eq!(checked_gcd(-6, 15), Ok(3));
        assert_eq!(checked_gcd(0, -4), Ok(4));
        assert_eq!(checked_gcd(0, 0), Ok(0));
        assert_eq!(checked_lcm(4, 6), Ok(12));
        assert_eq!(checked_lcm(-3, 5), Ok(15));
        assert_eq!(checked_lcm(0, 5), Ok(0));
        assert!(checked_gcd(i64::MIN, 1).is_err());
        assert!(checked_lcm(i64::MIN, 2).is_err());
        assert!(checked_lcm(i64::MAX, 3).is_err());
    }

    #[test]
    fn lcm_with_zero_returns_before_the_gcd() {
        // The early return for a zero argument must not reach `checked_gcd`, which rejects
        // `i64::MIN`.
        assert_eq!(checked_lcm(0, i64::MIN), Ok(0));
        assert_eq!(checked_lcm(i64::MIN, 0), Ok(0));
    }
}
