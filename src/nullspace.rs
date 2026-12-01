//! A basis of the dimensionless groups: the integer nullspace of the dimension matrix.
//!
//! Status: planned. Row `NULLSPACE-BASIS` writes this module and its test file
//! `tests/nullspace.rs`, and sets `status: implemented` in `spec/nullspace.yaml`. Nothing else
//! is in this file yet.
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
//!    (exact Rational values).
//! 3. Multiply v by the least common multiple of the denominators of its entries, then
//!    divide by the greatest common divisor of the (integer) entries. The entry v[j] stays
//!    greater than 0. Write the integers in the next row of out.
//! ```
//!
//! The entries fit in `i64` (the bound of `crate::matrix`); an entry that does not fit is
//! `Error::NoValue` all the same (checked arithmetic, no `as` cast).
