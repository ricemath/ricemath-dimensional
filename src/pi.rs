//! Buckingham pi groups for a chosen set of repeating variables.
//!
//! Status: implemented. Row `PI-GROUPS` writes this module and its test file `tests/pi.rs`, and
//! sets `status: implemented` in `spec/pi.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn default_repeating(vars: &[Dimension], out: &mut [usize]) -> Result<usize, Error>
//! pub fn pi_groups(vars: &[Dimension], repeating: &[usize],
//!     out: &mut [[Rational; MAX_VARIABLES]]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/pi.yaml` | `default_repeating`, `pi_groups` | `exact.tsv default_repeating`, `pi_groups` |
//!
//! `default_repeating`: writes the pivot columns of `crate::matrix::Echelon::new(vars)` (the
//! first independent variables in index order, `r = rank` values) to `out[0..r]` and returns
//! `r`. Input rules: `check_variables(vars)` (name `vars`), then `out.len() >= r` (name `out`).
//!
//! `pi_groups`: one group for each variable `q` that is not repeating, in increasing order of
//! `q`. Group `g` is `vars[q] * prod_j vars[repeating[j]]^a_j`, with the exponents written to
//! `out[g]`: `out[g][q] = 1`, `out[g][repeating[j]] = a_j`, every other entry 0 (entries `n..16`
//! too). The exponents `a_j` solve `sum_j a_j vars[repeating[j]] = -vars[q]` exactly; they may
//! be fractions (for example 1/2). Returns `k = n - rank`. The rows of `out` from `k` on are not
//! changed.
//!
//! Input rules of `pi_groups` (checked first, in this order): `check_variables(vars)` (name
//! `vars`); then name `repeating`: each index is less than `n`, no index is twice in it,
//! `repeating.len() == rank`, and the repeating variables are independent (the rank of their
//! own dimension matrix is `rank`); then `out.len() >= k` (name `out`). An empty `repeating`
//! is valid when the rank is 0 (then each group is one variable).
//!
//! Method (the result is unique, so the fixtures compare it exactly):
//!
//! ```text
//! 1. Make a local array cols: [Dimension; MAX_VARIABLES] = the repeating variables in the
//!    order of `repeating`, then the other variables in increasing index order.
//! 2. e = Echelon::new(&cols[..n])?. The repeating columns are independent and their count is
//!    the rank, so e.pivots() == [0, 1, ..., r-1].
//! 3. For the other variable at position p = r + g of cols (group g): a_j = -e.entry(j, p).
//! ```
//!
//! Test the independence of `repeating` with `Echelon::new` of the repeating variables alone
//! (rank equal to `repeating.len()`).

use crate::dimension::Dimension;
use crate::error::{Error, Rule, check, invalid, too_large};
use crate::float::Float;
use crate::matrix::{Echelon, MAX_EXPONENT, MAX_VARIABLES, check_variables};
use crate::rational::Rational;

/// Chooses measurements that can cancel the units of the others. Use it when you have no preferred choice.
///
/// The pivot columns of the dimension matrix: the default repeating variables.
///
/// Writes the `r = rank` pivot columns of [`Echelon::new`]`(vars)` (the first independent
/// variables in index order) to `out[0..r]` and returns `r`.
///
/// # Usage
///
/// Use it to pick a valid repeating set for [`pi_groups`] when you have no preference. If you
/// want chosen variables (for example density, speed and length), pass your own indices to
/// [`pi_groups`] instead. `vars` holds 1 to 16 dimensions; `out` needs at least `rank` slots.
/// Common mistake: using the full length of `out` as the count; use the returned rank.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`vars`) when `vars` is empty, holds more than 16 variables, or
/// an exponent is larger than 16 in magnitude; (`out`) when `out` holds fewer than `rank`
/// indices.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::Dimension;
/// use ricemath_dimensional::pi::default_repeating;
/// // Area, length and time: the pivots are area (column 0) and time (column 2).
/// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
/// let mut out = [0_usize; 3];
/// assert_eq!(default_repeating(&vars, &mut out), Ok(2));
/// assert_eq!(out[0], 0);
/// assert_eq!(out[1], 2);
/// ```
///
/// # See also
///
/// - [`pi_groups`]: builds the groups from this set or from your own.
/// - [`crate::matrix::Echelon::pivots`]: the same indices as a borrowed slice.
///
/// # References
/// Method: [docs/methods/pi.md#default_repeating](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/pi.md#default_repeating).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: open gap: Gauss-Jordan elimination; no source was read.
///
/// # How it fits
/// Pass the written positions to [`crate::pi::pi_groups`], or use [`crate::pi::repeating_by_preference`] to control selection order.
/// Read about [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
pub fn default_repeating(vars: &[Dimension], out: &mut [usize]) -> Result<usize, Error> {
    check_variables(vars)?;
    let form = Echelon::new(vars)?;
    let rank = form.rank();
    if out.len() < rank {
        return Err(invalid("out", "must hold rank indices"));
    }
    for (slot, &pivot) in out.iter_mut().zip(form.pivots()) {
        *slot = pivot;
    }
    Ok(rank)
}

/// Chooses measurements that can cancel the units of the others in your preferred order. Use it when some measurements are easier to control.
///
/// Selects the first independent variables in the supplied preference order.
///
/// # Usage
/// Pass a permutation of all variable indices. The returned rank counts the entries
/// written to `out`, in preference order; later entries remain unchanged.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `vars`, then a non-permutation `order`,
/// then an `out` shorter than the rank, with the corresponding argument name.
///
/// # Examples
/// ```
/// use ricemath_dimensional::{Dimension, pi::repeating_by_preference};
/// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
/// let mut out = [0; 2];
/// assert_eq!(repeating_by_preference(&vars, &[1, 0, 2], &mut out), Ok(2));
/// assert_eq!(out, [1, 2]);
/// ```
///
/// # See also
/// [`default_repeating`] uses index order; [`is_repeating_set`] checks a chosen set.
///
/// # References
/// Method: [docs/methods/pi.md#repeating_by_preference](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/pi.md#repeating_by_preference).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: open gap: Gauss-Jordan elimination; no source was read.
///
/// # How it fits
/// Pass its selected positions to [`crate::pi::pi_groups`], or use [`crate::pi::default_repeating`] for input order.
/// Read about [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
pub fn repeating_by_preference(
    vars: &[Dimension],
    order: &[usize],
    out: &mut [usize],
) -> Result<usize, Error> {
    check_variables(vars)?;
    if order.len() != vars.len() {
        return Err(invalid(
            "order",
            "must be a permutation of the variable indices",
        ));
    }
    check_indices(vars, order, "order")?;
    let mut columns = [Dimension::DIMENSIONLESS; MAX_VARIABLES];
    for (slot, &index) in columns.iter_mut().zip(order) {
        *slot = vars.get(index).copied().unwrap_or(Dimension::DIMENSIONLESS);
    }
    let form = Echelon::new(columns.get(..vars.len()).unwrap_or(&[]))?;
    let rank = form.rank();
    if out.len() < rank {
        return Err(invalid("out", "must hold rank indices"));
    }
    for (slot, &pivot) in out.iter_mut().zip(form.pivots()) {
        *slot = order.get(pivot).copied().unwrap_or(0);
    }
    Ok(rank)
}

/// Checks whether your chosen measurements can cancel all the other units. Use it before you build groups with a chosen set.
///
/// Whether the chosen variables form an independent set spanning all dimensions.
///
/// # Usage
/// A set with the wrong count or dependent dimensions returns `false`. An empty
/// set is valid exactly when all variables are dimensionless.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `vars`, then for an out-of-range
/// or duplicate index in `repeating` (name `repeating`).
///
/// # Examples
/// ```
/// use ricemath_dimensional::{Dimension, pi::is_repeating_set};
/// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
/// assert_eq!(is_repeating_set(&vars, &[1, 2]), Ok(true));
/// assert_eq!(is_repeating_set(&vars, &[0, 1]), Ok(false));
/// ```
///
/// # See also
/// [`repeating_by_preference`] selects a set; [`pi_groups`] builds its groups.
///
/// # References
/// Method: [docs/methods/pi.md#is_repeating_set](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/pi.md#is_repeating_set).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: open gap: Gauss-Jordan elimination; no source was read.
///
/// # How it fits
/// Call it before [`crate::pi::pi_groups`] when checking a user-selected set, or let [`crate::pi::default_repeating`] choose one.
/// Read about [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
pub fn is_repeating_set(vars: &[Dimension], repeating: &[usize]) -> Result<bool, Error> {
    check_variables(vars)?;
    check_indices(vars, repeating, "repeating")?;
    let rank = Echelon::new(vars)?.rank();
    Ok(repeating.len() == rank && repeating_rank(vars, repeating)? == rank)
}

/// Validates indices before any rank calculation or output write.
fn check_indices(vars: &[Dimension], indices: &[usize], name: &'static str) -> Result<(), Error> {
    let mut seen = [false; MAX_VARIABLES];
    for &index in indices {
        if index >= vars.len() {
            return Err(invalid(
                name,
                "an index is not less than the number of variables",
            ));
        }
        if let Some(flag) = seen.get_mut(index) {
            if *flag {
                return Err(invalid(name, "an index is twice in it"));
            }
            *flag = true;
        }
    }
    Ok(())
}

/// Builds combinations of measurements whose units cancel. Use it when you want each remaining measurement to have its own comparison group.
///
/// The Buckingham pi groups of `repeating`, with exact rational exponents.
///
/// One group for each variable `q` that is not repeating, in increasing order of `q`. Group
/// `g` is `vars[q] * prod_j vars[repeating[j]]^a_j`. The exponents `a_j` solve
/// `sum_j a_j * vars[repeating[j]] = -vars[q]` exactly (the repeating columns first, then
/// the reduced row echelon form: `a_j = -R[j][p]`). They are written to `out[g]`:
/// `out[g][q] = 1`, `out[g][repeating[j]] = a_j`, and every other entry is 0. Returns
/// `k = vars.len() - rank`. Rows of `out` from `k` on are not changed.
///
/// Checked in this order: `vars` (1 to 16 variables, every exponent at most 16 in
/// magnitude); then `repeating` (each index is less than `n`, no index is twice, the length
/// is the rank, and the repeating variables are independent); then `out.len() >= k`. An empty
/// `repeating` is valid when the rank is 0.
///
/// # Usage
///
/// Use it to build the dimensionless groups of a problem for a repeating set you choose. For
/// a default set, get it from [`default_repeating`]; for integer-only vectors, call
/// [`crate::nullspace::nullspace_basis`]. `repeating` has exactly `rank` distinct indices of
/// independent variables. `out` needs `vars.len() - rank` rows.
/// Common mistake: a repeating set that is dependent (for example length, area and volume).
///
/// # Errors
///
/// [`Error::InvalidInput`] (`vars`) when `vars` is empty, holds more than 16 variables, or
/// an exponent is larger than 16 in magnitude; (`repeating`) when an index is not less than
/// `n`, an index is twice, the length is not the rank, or the repeating variables are not
/// independent; (`out`) when `out` holds fewer than `vars.len() - rank` groups.
/// [`Error::NoValue`] when a rational exponent does not fit in its integer type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::pi::pi_groups;
/// use ricemath_dimensional::{Dimension, Rational, MAX_VARIABLES};
/// // Area, length and time. Repeating area and time: length has exponent -1/2 on area.
/// let vars = [Dimension::AREA, Dimension::LENGTH, Dimension::TIME];
/// let mut out = [[Rational::ZERO; MAX_VARIABLES]; 1];
/// assert_eq!(pi_groups(&vars, &[0, 2], &mut out), Ok(1));
/// assert_eq!(out[0][0], Rational::new(-1, 2).unwrap());
/// assert_eq!(out[0][1], Rational::ONE);
/// assert_eq!(out[0][2], Rational::ZERO);
/// ```
///
/// # See also
///
/// - [`default_repeating`]: a valid repeating set when you have no preference.
/// - [`crate::nullspace::nullspace_basis`]: integer vectors, no repeating set.
/// - [`crate::matrix::product_dimension`]: checks that a group is dimensionless.
///
/// # References
/// Method: [docs/methods/pi.md#pi_groups](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/pi.md#pi_groups).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Choose positions with [`crate::pi::default_repeating`], then pass a written row to [`crate::pi::pi_value`] if its powers meet that function's limits.
/// Read about [Gauss–Jordan elimination](https://en.wikipedia.org/wiki/Gaussian_elimination) on Wikipedia.
pub fn pi_groups(
    vars: &[Dimension],
    repeating: &[usize],
    out: &mut [[Rational; MAX_VARIABLES]],
) -> Result<usize, Error> {
    check_variables(vars)?;
    let rank = Echelon::new(vars)?.rank();
    check_repeating(vars, repeating, rank)?;
    let groups = vars.len() - rank;
    if out.len() < groups {
        return Err(invalid("out", "must hold n - rank groups"));
    }
    let (width, columns, origin) = permuted(vars, repeating);
    let form = Echelon::new(columns.get(..width).unwrap_or(&[]))?;
    for (offset, row) in out.iter_mut().enumerate().take(groups) {
        let at = rank + offset;
        let variable = origin.get(at).copied().unwrap_or(0);
        fill_row(row, &form, repeating, variable, at)?;
    }
    Ok(groups)
}

/// Input rule of `repeating`: range, no duplicate, count equal to `rank`, independent.
fn check_repeating(vars: &[Dimension], repeating: &[usize], rank: usize) -> Result<(), Error> {
    let mut seen = [false; MAX_VARIABLES];
    for &index in repeating {
        if index >= vars.len() {
            return Err(invalid(
                "repeating",
                "an index is not less than the number of variables",
            ));
        }
        let Some(flag) = seen.get_mut(index) else {
            return Err(invalid(
                "repeating",
                "an index is not less than the number of variables",
            ));
        };
        if *flag {
            return Err(invalid("repeating", "an index is twice in it"));
        }
        *flag = true;
    }
    if repeating.len() != rank {
        return Err(invalid("repeating", "must hold rank indices"));
    }
    if repeating_rank(vars, repeating)? != rank {
        return Err(invalid(
            "repeating",
            "the repeating variables are not independent",
        ));
    }
    Ok(())
}

/// The rank of the repeating variables alone. An empty set has rank 0.
fn repeating_rank(vars: &[Dimension], repeating: &[usize]) -> Result<usize, Error> {
    if repeating.is_empty() {
        return Ok(0);
    }
    let mut columns = [Dimension::DIMENSIONLESS; MAX_VARIABLES];
    for (slot, &index) in columns.iter_mut().zip(repeating) {
        if let Some(var) = vars.get(index) {
            *slot = *var;
        }
    }
    let width = repeating.len();
    let slice = columns.get(..width).unwrap_or(&[]);
    Ok(Echelon::new(slice)?.rank())
}

/// Repeating columns first, then the other variables in increasing index order.
fn permuted(
    vars: &[Dimension],
    repeating: &[usize],
) -> (usize, [Dimension; MAX_VARIABLES], [usize; MAX_VARIABLES]) {
    let mut columns = [Dimension::DIMENSIONLESS; MAX_VARIABLES];
    let mut origin = [0_usize; MAX_VARIABLES];
    let mut pos = 0_usize;
    for &index in repeating {
        pos = store(&mut columns, &mut origin, pos, vars, index);
    }
    for index in 0..vars.len() {
        if !repeating.contains(&index) {
            pos = store(&mut columns, &mut origin, pos, vars, index);
        }
    }
    (pos, columns, origin)
}

/// Writes variable `index` at column `pos` and returns the next column.
fn store(
    columns: &mut [Dimension; MAX_VARIABLES],
    origin: &mut [usize; MAX_VARIABLES],
    pos: usize,
    vars: &[Dimension],
    index: usize,
) -> usize {
    if let Some(var) = vars.get(index) {
        if let Some(slot) = columns.get_mut(pos) {
            *slot = *var;
        }
    }
    if let Some(slot) = origin.get_mut(pos) {
        *slot = index;
    }
    pos + 1
}

/// Group of the free variable `variable` at permuted column `at`: exponent 1 there,
/// `a_j = -e.entry(j, at)` on the repeating variables, and 0 everywhere else.
fn fill_row(
    row: &mut [Rational; MAX_VARIABLES],
    form: &Echelon,
    repeating: &[usize],
    variable: usize,
    at: usize,
) -> Result<(), Error> {
    row.fill(Rational::ZERO);
    for (pivot, &index) in repeating.iter().enumerate() {
        let exponent = crate::rational::neg(form.entry(pivot, at))?;
        if let Some(slot) = row.get_mut(index) {
            *slot = exponent;
        }
    }
    if let Some(slot) = row.get_mut(variable) {
        *slot = Rational::ONE;
    }
    Ok(())
}

/// Calculates the value of a combination whose units cancel. Use it after you have chosen the powers of the measurements.
///
/// Evaluates a pi group with integer or half-integer exponents.
/// # Usage
/// Supply positive values in exponent order. Products use scaled arithmetic.
/// # Errors
/// Returns [`Error::InvalidInput`] for `group` outside 1 to 16 half-integers of
/// magnitude at most 16, then `values` of wrong length or not finite and positive.
/// Returns [`Error::NoValue`] if the result overflows the float type.
/// # Examples
/// ```
/// use ricemath_dimensional::{Rational, pi::pi_value};
/// assert_eq!(pi_value(&[Rational::from_int(-1)], &[4.0]), Ok(0.25));
/// ```
/// # See also
/// [`pi_groups`] constructs groups; [`prototype_value`] preserves their values.
///
/// # References
/// Method: [docs/methods/pi.md#pi_value](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/pi.md#pi_value).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::pi::pi_groups`] to derive dimension-canceling powers, or [`crate::pi::prototype_value`] to match a group between two systems.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
pub fn pi_value<T: Float>(group: &[Rational], values: &[T]) -> Result<T, Error> {
    let powers = half_powers(group)?;
    check_values(values, group.len(), "values")?;
    evaluate(&powers, values, None)
}

/// Finds a measurement for a full-size system that keeps the same comparison number as a model. Use it to match one group between the two systems.
///
/// Solves for a prototype value that preserves the model's pi group.
/// # Usage
/// Supply positive finite entries; the validated prototype placeholder is unused.
/// # Errors
/// Returns [`Error::InvalidInput`] for `group` as in [`pi_value`], `model` then
/// `prototype` for invalid values, then `unknown` unless it indexes exponent 1 or -1.
/// Returns [`Error::NoValue`] if the result overflows the float type.
/// # Examples
/// ```
/// use ricemath_dimensional::{Rational, pi::prototype_value};
/// let group = [Rational::ONE, Rational::from_int(-1)];
/// assert_eq!(prototype_value(&group, &[2.0, 4.0], &[1.0, 8.0], 0), Ok(4.0));
/// ```
/// # See also
/// [`pi_value`] evaluates the preserved product; [`pi_groups`] constructs groups.
///
/// # References
/// Method: [docs/methods/pi.md#prototype_value](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/pi.md#prototype_value).
/// Sources: `Buckingham pi theorem and dimensional analysis, textbook form (the spec names no single work) (unknown, unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::pi::pi_value`] to compare group values and [`crate::pi::pi_groups`] to derive the group powers.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
pub fn prototype_value<T: Float>(
    group: &[Rational],
    model: &[T],
    prototype: &[T],
    unknown: usize,
) -> Result<T, Error> {
    let powers = half_powers(group)?;
    check_values(model, group.len(), "model")?;
    check_values(prototype, group.len(), "prototype")?;
    let power = powers.get(unknown).copied().unwrap_or(0);
    if unknown >= group.len() || power.abs() != 2 {
        return Err(invalid("unknown", "must index an exponent of 1 or -1"));
    }
    evaluate(&powers, model, Some((prototype, unknown, power / 2)))
}

fn half_powers(group: &[Rational]) -> Result<[i64; MAX_VARIABLES], Error> {
    if group.is_empty() || group.len() > MAX_VARIABLES {
        return Err(invalid("group", "must hold 1 to 16 exponents"));
    }
    let mut powers = [0; MAX_VARIABLES];
    for (slot, &a) in powers.iter_mut().zip(group) {
        if a.denom() > 2 || a.numer().abs() > i128::from(MAX_EXPONENT) * a.denom() {
            return Err(invalid("group", "requires half-integers within +/-16"));
        }
        *slot = i64::try_from(a.numer() * (2 / a.denom())).map_err(|_| too_large())?;
    }
    Ok(powers)
}
fn check_values<T: Float>(values: &[T], n: usize, name: &'static str) -> Result<(), Error> {
    if values.len() != n {
        return Err(invalid(name, "must have the same length as group"));
    }
    for &value in values {
        check(name, value, Rule::Positive)?;
    }
    Ok(())
}
fn evaluate<T: Float>(h: &[i64], m: &[T], p: Option<(&[T], usize, i64)>) -> Result<T, Error> {
    const CAPACITY: usize = 2 + 2 * 16 * 32;
    let mut num = [T::ONE; CAPACITY];
    let mut den = num;
    let (mut top, mut bottom) = (num.iter_mut(), den.iter_mut());
    for (j, (&h, &value)) in h.iter().zip(m).enumerate() {
        let (c, other) = match p {
            Some((_, unknown, _)) if j == unknown => (2, None),
            Some((p, _, sign)) => (h * sign, p.get(j).copied()),
            None => (h, None),
        };
        for _ in 0..c.abs() {
            if let Some(slot) = if c > 0 { top.next() } else { bottom.next() } {
                *slot = value;
            }
            if let Some(value) = other {
                if let Some(slot) = if c > 0 { bottom.next() } else { top.next() } {
                    *slot = value;
                }
            }
        }
    }
    let (ni, di) = (CAPACITY - top.len(), CAPACITY - bottom.len());
    crate::scaled::sqrt_ratio(num.get(..ni).unwrap_or(&[]), den.get(..di).unwrap_or(&[]))
}
