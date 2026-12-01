//! Named numbers of fluid forces: Strouhal, Knudsen, Weber, capillary and Bond.
//!
//! Status: implemented. Row `FLUID-FORCES-AND-MASS-TRANSFER` writes this module and its test file
//! `tests/forces.rs`, and
//! sets `status: implemented` in `spec/forces.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn strouhal<T: Float>(f: T, l: T, v: T) -> Result<T, Error>
//! pub fn knudsen<T: Float>(lambda: T, l: T) -> Result<T, Error>
//! pub fn weber<T: Float>(rho: T, v: T, l: T, sigma: T) -> Result<T, Error>
//! pub fn capillary<T: Float>(mu: T, v: T, sigma: T) -> Result<T, Error>
//! pub fn bond<T: Float>(drho: T, g: T, l: T, sigma: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/forces.yaml` | `strouhal`, `knudsen`, `weber`, `capillary`, `bond` | `values.tsv strouhal`, ... |
//!
//! Each function, its input rules (checked first, in the order of the signature; `P` finite and
//! greater than 0, `N` finite and not negative, `F` finite, as `crate::error::Rule`) and its
//! method: one call of `crate::scaled::ratio(num, den)` with the factors in exactly this order
//! (the tolerances of the fixture rows were measured with a float mirror of this order):
//!
//! ```text
//! strouhal: f N, l P, v P; ratio(&[f, l], &[v])
//! knudsen: lambda P, l P; ratio(&[lambda], &[l])
//! weber: rho P, v N, l P, sigma P; ratio(&[rho, v, v, l], &[sigma])
//! capillary: mu P, v N, sigma P; ratio(&[mu, v], &[sigma])
//! bond: drho F, g P, l P, sigma P; ratio(&[drho, g, l, l], &[sigma])
//! ```
//!
//! - `strouhal`: the Strouhal number `Sr = f l / v`: frequency `f`, length `l`, speed `v`.
//! - `knudsen`: the Knudsen number `Kn = lambda / l`: mean free path `lambda`, length `l`.
//! - `weber`: the Weber number `We = rho v^2 l / sigma`: density `rho`, speed `v`, length `l`,
//!   surface tension `sigma`.
//! - `capillary`: the capillary number `Ca = mu v / sigma`: dynamic viscosity `mu`, speed `v`,
//!   surface tension `sigma`.
//! - `bond`: the Bond number `Bo = drho g l^2 / sigma`: density difference `drho` (any sign),
//!   acceleration of gravity `g`, length `l`, surface tension `sigma`.
//!
//! Use `crate::error::check(name, value, rule)` for each argument (it returns the value).
//! A rule `F, not 0` is `Rule::Finite` and then an explicit test for 0 with the name of the
//! argument and the reason "must not be 0" (no `==` on floats: test `!(x.abs() > T::ZERO)`).
//! A value that is not finite in the type is `Error::NoValue` (`ratio` does this). Copy the
//! docs and tests of `crate::flow` (seed).

use crate::error::{Error, Rule, check};
use crate::float::Float;
use crate::scaled::ratio;

/// The Strouhal number `Sr = f l / v`.
///
/// Frequency `f` is finite and nonnegative; length `l` and speed `v` are finite and positive.
///
/// # Examples
///
/// ```
/// // Test numbers in a coherent system of units.
/// let value = ricemath_dimensional::forces::strouhal(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite in the type.
pub fn strouhal<T: Float>(f: T, l: T, v: T) -> Result<T, Error> {
    let f = check("f", f, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[f, l], &[v])
}

/// The Knudsen number `Kn = lambda / l`.
///
/// Mean free path `lambda` and length `l` are finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite in the type.
pub fn knudsen<T: Float>(lambda: T, l: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[lambda], &[l])
}

/// The Weber number `We = rho v^2 l / sigma`.
///
/// Density `rho`, length `l` and surface tension `sigma` are finite and positive; speed `v`
/// is finite and nonnegative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite in the type.
pub fn weber<T: Float>(rho: T, v: T, l: T, sigma: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[rho, v, v, l], &[sigma])
}

/// The capillary number `Ca = mu v / sigma`.
///
/// Viscosity `mu` and surface tension `sigma` are finite and positive; speed `v` is finite
/// and nonnegative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite in the type.
pub fn capillary<T: Float>(mu: T, v: T, sigma: T) -> Result<T, Error> {
    let mu = check("mu", mu, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[mu, v], &[sigma])
}

/// The Bond number `Bo = drho g l^2 / sigma`.
///
/// Density difference `drho` is finite with any sign; gravity `g`, length `l` and surface
/// tension `sigma` are finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite in the type.
pub fn bond<T: Float>(drho: T, g: T, l: T, sigma: T) -> Result<T, Error> {
    let drho = check("drho", drho, Rule::Finite)?;
    let g = check("g", g, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[drho, g, l, l], &[sigma])
}
