//! Named numbers of free convection and heating by flow: Grashof, Rayleigh, Richardson and Eckert.
//!
//! Status: implemented. Row `HEAT-TRANSFER-AND-CONVECTION` writes this module and its test file
//! `tests/convection.rs`, and
//! sets `status: implemented` in `spec/convection.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn grashof<T: Float>(g: T, beta: T, dt: T, l: T, nu: T) -> Result<T, Error>
//! pub fn rayleigh<T: Float>(g: T, beta: T, dt: T, l: T, nu: T, alpha: T) -> Result<T, Error>
//! pub fn richardson<T: Float>(g: T, beta: T, dt: T, l: T, v: T) -> Result<T, Error>
//! pub fn eckert<T: Float>(v: T, cp: T, dt: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/convection.yaml` | `grashof`, `rayleigh`, `richardson`, `eckert` | `values.tsv grashof`, ... |
//!
//! Each function, its input rules (checked first, in the order of the signature; `P` finite and
//! greater than 0, `N` finite and not negative, `F` finite, as `crate::error::Rule`) and its
//! method: one call of `crate::scaled::ratio(num, den)` with the factors in exactly this order
//! (the tolerances of the fixture rows were measured with a float mirror of this order):
//!
//! ```text
//! grashof: g P, beta F, dt F, l P, nu P; ratio(&[g, beta, dt, l, l, l], &[nu, nu])
//! rayleigh: g P, beta F, dt F, l P, nu P, alpha P; ratio(&[g, beta, dt, l, l, l], &[nu, alpha])
//! richardson: g P, beta F, dt F, l P, v P; ratio(&[g, beta, dt, l], &[v, v])
//! eckert: v N, cp P, dt F, not 0; ratio(&[v, v], &[cp, dt])
//! ```
//!
//! - `grashof`: the Grashof number `Gr = g beta dt l^3 / nu^2`: acceleration of gravity `g`,
//!   expansion coefficient `beta` (any sign), temperature difference `dt` (any sign), length
//!   `l`, kinematic viscosity `nu`.
//! - `rayleigh`: the Rayleigh number `Ra = g beta dt l^3 / (nu alpha)`: as `grashof`, and
//!   thermal diffusivity `alpha`.
//! - `richardson`: the Richardson number `Ri = g beta dt l / v^2`: acceleration of gravity `g`,
//!   expansion coefficient `beta` (any sign), temperature difference `dt` (any sign), length
//!   `l`, speed `v`.
//! - `eckert`: the Eckert number `Ec = v^2 / (cp dt)`: speed `v`, specific heat `cp`,
//!   temperature difference `dt` (any sign, not 0).
//!
//! Use `crate::error::check(name, value, rule)` for each argument (it returns the value).
//! A rule `F, not 0` is `Rule::Finite` and then an explicit test for 0 with the name of the
//! argument and the reason "must not be 0" (no `==` on floats: test `!(x.abs() > T::ZERO)`).
//! A value that is not finite in the type is `Error::NoValue` (`ratio` does this). Copy the
//! docs and tests of `crate::flow` (seed).

use crate::error::{Error, Rule, check, invalid};
use crate::float::Float;
use crate::scaled::ratio;

/// The Grashof number `Gr = g beta dt l^3 / nu^2`, computed by the scaled method.
///
/// `g` must be finite and positive.
/// `beta` must be finite with any sign.
/// `dt` must be finite with any sign.
/// `l` must be finite and positive.
/// `nu` must be finite and positive.
///
/// # Examples
///
/// ```
/// let value = ricemath_dimensional::convection::grashof(2.0_f64, 0.5, 4.0, 2.0, 2.0).unwrap();
/// assert_eq!(value.to_bits(), 8.0_f64.to_bits());
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn grashof<T: Float>(g: T, beta: T, dt: T, l: T, nu: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let beta = check("beta", beta, Rule::Finite)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    ratio(&[g, beta, dt, l, l, l], &[nu, nu])
}

/// The Rayleigh number `Ra = g beta dt l^3 / (nu alpha)`, computed by the scaled method.
///
/// `g` must be finite and positive.
/// `beta` must be finite with any sign.
/// `dt` must be finite with any sign.
/// `l` must be finite and positive.
/// `nu` must be finite and positive.
/// `alpha` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn rayleigh<T: Float>(g: T, beta: T, dt: T, l: T, nu: T, alpha: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let beta = check("beta", beta, Rule::Finite)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    let alpha = check("alpha", alpha, Rule::Positive)?;
    ratio(&[g, beta, dt, l, l, l], &[nu, alpha])
}

/// The Richardson number `Ri = g beta dt l / v^2`, computed by the scaled method.
///
/// `g` must be finite and positive.
/// `beta` must be finite with any sign.
/// `dt` must be finite with any sign.
/// `l` must be finite and positive.
/// `v` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn richardson<T: Float>(g: T, beta: T, dt: T, l: T, v: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let beta = check("beta", beta, Rule::Finite)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l = check("l", l, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[g, beta, dt, l], &[v, v])
}

/// The Eckert number `Ec = v^2 / (cp dt)`, computed by the scaled method.
///
/// `v` must be finite and nonnegative.
/// `cp` must be finite and positive.
/// `dt` must be finite with any sign and nonzero.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn eckert<T: Float>(v: T, cp: T, dt: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let cp = check("cp", cp, Rule::Positive)?;
    let dt = check("dt", dt, Rule::Finite)?;
    if !(dt.abs() > T::ZERO) {
        return Err(invalid("dt", "must not be 0"));
    }
    ratio(&[v, v], &[cp, dt])
}
