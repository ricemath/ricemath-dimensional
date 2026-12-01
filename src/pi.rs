//! Buckingham pi groups for a chosen set of repeating variables.
//!
//! Status: planned. Row `PI-GROUPS` writes this module and its test file `tests/pi.rs`, and
//! sets `status: implemented` in `spec/pi.yaml`. Nothing else is in this file yet.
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
