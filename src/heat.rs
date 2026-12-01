//! Named numbers of heat transfer: Prandtl, Nusselt, Biot, Peclet, Stanton and Fourier.
//!
//! Status: implemented. Row `HEAT-TRANSFER-AND-CONVECTION` writes this module and its test file
//! `tests/heat.rs`, and
//! sets `status: implemented` in `spec/heat.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn prandtl<T: Float>(cp: T, mu: T, k: T) -> Result<T, Error>
//! pub fn nusselt<T: Float>(h: T, l: T, k: T) -> Result<T, Error>
//! pub fn biot<T: Float>(h: T, l: T, k: T) -> Result<T, Error>
//! pub fn peclet<T: Float>(v: T, l: T, alpha: T) -> Result<T, Error>
//! pub fn stanton<T: Float>(h: T, rho: T, v: T, cp: T) -> Result<T, Error>
//! pub fn fourier<T: Float>(alpha: T, t: T, l: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/heat.yaml` | `prandtl`, `nusselt`, `biot`, `peclet`, `stanton`, `fourier` | `values.tsv prandtl`, ... |
//!
//! Each function, its input rules (checked first, in the order of the signature; `P` finite and
//! greater than 0, `N` finite and not negative, `F` finite, as `crate::error::Rule`) and its
//! method: one call of `crate::scaled::ratio(num, den)` with the factors in exactly this order
//! (the tolerances of the fixture rows were measured with a float mirror of this order):
//!
//! ```text
//! prandtl: cp P, mu P, k P; ratio(&[cp, mu], &[k])
//! nusselt: h N, l P, k P; ratio(&[h, l], &[k])
//! biot: h N, l P, k P; ratio(&[h, l], &[k])
//! peclet: v N, l P, alpha P; ratio(&[v, l], &[alpha])
//! stanton: h N, rho P, v P, cp P; ratio(&[h], &[rho, v, cp])
//! fourier: alpha P, t N, l P; ratio(&[alpha, t], &[l, l])
//! ```
//!
//! - `prandtl`: the Prandtl number `Pr = cp mu / k`: specific heat `cp`, dynamic viscosity
//!   `mu`, thermal conductivity `k`.
//! - `nusselt`: the Nusselt number `Nu = h l / k`: heat transfer coefficient `h`, length `l`,
//!   thermal conductivity `k` of the fluid.
//! - `biot`: the Biot number `Bi = h l / k`: heat transfer coefficient `h`, length `l`, thermal
//!   conductivity `k` of the solid.
//! - `peclet`: the heat transfer Peclet number `Pe = v l / alpha`: speed `v`, length `l`,
//!   thermal diffusivity `alpha`.
//! - `stanton`: the Stanton number `St = h / (rho v cp)`: heat transfer coefficient `h`,
//!   density `rho`, speed `v`, specific heat `cp`.
//! - `fourier`: the Fourier number `Fo = alpha t / l^2`: thermal diffusivity `alpha`, time `t`,
//!   length `l`.
//!
//! Use `crate::error::check(name, value, rule)` for each argument (it returns the value).
//! A rule `F, not 0` is `Rule::Finite` and then an explicit test for 0 with the name of the
//! argument and the reason "must not be 0" (no `==` on floats: test `!(x.abs() > T::ZERO)`).
//! A value that is not finite in the type is `Error::NoValue` (`ratio` does this). Copy the
//! docs and tests of `crate::flow` (seed).

use crate::error::{Error, Rule, check};
use crate::float::Float;
use crate::scaled::ratio;

/// The Prandtl number `Pr = cp mu / k`, computed by the scaled method.
///
/// `cp` must be finite and positive.
/// `mu` must be finite and positive.
/// `k` must be finite and positive.
///
/// # Examples
///
/// ```
/// let value = ricemath_dimensional::heat::prandtl(2.0_f64, 3.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn prandtl<T: Float>(cp: T, mu: T, k: T) -> Result<T, Error> {
    let cp = check("cp", cp, Rule::Positive)?;
    let mu = check("mu", mu, Rule::Positive)?;
    let k = check("k", k, Rule::Positive)?;
    ratio(&[cp, mu], &[k])
}

/// The Nusselt number `Nu = h l / k`, computed by the scaled method.
///
/// `h` must be finite and nonnegative.
/// `l` must be finite and positive.
/// `k` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn nusselt<T: Float>(h: T, l: T, k: T) -> Result<T, Error> {
    let h = check("h", h, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let k = check("k", k, Rule::Positive)?;
    ratio(&[h, l], &[k])
}

/// The Biot number `Bi = h l / k`, computed by the scaled method.
///
/// `h` must be finite and nonnegative.
/// `l` must be finite and positive.
/// `k` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn biot<T: Float>(h: T, l: T, k: T) -> Result<T, Error> {
    let h = check("h", h, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let k = check("k", k, Rule::Positive)?;
    ratio(&[h, l], &[k])
}

/// The Peclet number `Pe = v l / alpha`, computed by the scaled method.
///
/// `v` must be finite and nonnegative.
/// `l` must be finite and positive.
/// `alpha` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn peclet<T: Float>(v: T, l: T, alpha: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let alpha = check("alpha", alpha, Rule::Positive)?;
    ratio(&[v, l], &[alpha])
}

/// The Stanton number `St = h / (rho v cp)`, computed by the scaled method.
///
/// `h` must be finite and nonnegative.
/// `rho` must be finite and positive.
/// `v` must be finite and positive.
/// `cp` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn stanton<T: Float>(h: T, rho: T, v: T, cp: T) -> Result<T, Error> {
    let h = check("h", h, Rule::NonNegative)?;
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    let cp = check("cp", cp, Rule::Positive)?;
    ratio(&[h], &[rho, v, cp])
}

/// The Fourier number `Fo = alpha t / l^2`, computed by the scaled method.
///
/// `alpha` must be finite and positive.
/// `t` must be finite and nonnegative.
/// `l` must be finite and positive.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] means the result is not finite in the type.
pub fn fourier<T: Float>(alpha: T, t: T, l: T) -> Result<T, Error> {
    let alpha = check("alpha", alpha, Rule::Positive)?;
    let t = check("t", t, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[alpha, t], &[l, l])
}
