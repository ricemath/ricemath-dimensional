//! Named numbers of mass transfer: Schmidt, Sherwood, Lewis and the mass transfer Peclet number.
//!
//! Status: implemented. Each argument is checked in signature order before the scaled
//! product is evaluated. Arguments use one coherent unit system; no units are converted.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/mass.yaml` | `schmidt`, `sherwood`, `lewis`, `mass_peclet` | `values.tsv schmidt`, ... |
//!
//! Each function, its input rules (checked first, in the order of the signature; `P` finite and
//! greater than 0, `N` finite and not negative, `F` finite, as `crate::error::Rule`) and its
//! method: one call of `crate::scaled::ratio(num, den)` with the factors in exactly this order
//! (the tolerances of the fixture rows were measured with a float mirror of this order):
//!
//! ```text
//! schmidt: nu P, d P; ratio(&[nu], &[d])
//! sherwood: hm N, l P, d P; ratio(&[hm, l], &[d])
//! lewis: alpha P, d P; ratio(&[alpha], &[d])
//! mass_peclet: v N, l P, d P; ratio(&[v, l], &[d])
//! ```
//!
//! - `schmidt`: the Schmidt number `Sc = nu / d`: kinematic viscosity `nu`, mass diffusivity `d`.
//! - `sherwood`: the Sherwood number `Sh = hm l / d`: mass transfer coefficient `hm`, length
//!   `l`, mass diffusivity `d`.
//! - `lewis`: the Lewis number `Le = alpha / d`: thermal diffusivity `alpha`, mass diffusivity `d`.
//! - `mass_peclet`: the mass transfer Peclet number `Pe_m = v l / d`: speed `v`, length `l`,
//!   mass diffusivity `d`.
//!
use crate::error::{Error, Rule, check};
use crate::float::Float;
use crate::scaled::ratio;

/// The Schmidt number `Sc = nu / d`: kinematic viscosity `nu` (P), mass diffusivity `d` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn schmidt<T: Float>(nu: T, d: T) -> Result<T, Error> {
    let nu = check("nu", nu, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[nu], &[d])
}

/// The Sherwood number `Sh = hm l / d`: mass transfer coefficient `hm` (N), length `l` (P),
/// mass diffusivity `d` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn sherwood<T: Float>(hm: T, l: T, d: T) -> Result<T, Error> {
    let hm = check("hm", hm, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[hm, l], &[d])
}

/// The Lewis number `Le = alpha / d`: thermal diffusivity `alpha` (P), mass diffusivity `d` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn lewis<T: Float>(alpha: T, d: T) -> Result<T, Error> {
    let alpha = check("alpha", alpha, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[alpha], &[d])
}

/// The mass transfer Peclet number `Pe_m = v l / d`: speed `v` (N), length `l` (P),
/// mass diffusivity `d` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn mass_peclet<T: Float>(v: T, l: T, d: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[v, l], &[d])
}
