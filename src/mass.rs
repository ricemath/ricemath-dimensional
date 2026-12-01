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
/// # Usage
///
/// Compare momentum diffusion with mass diffusion; use [`lewis`] for thermal diffusion.
/// In SI, kinematic viscosity `nu` and mass diffusivity `d` are both in m²/s.
/// Both inputs must be finite and strictly positive.
/// Do not pass dynamic viscosity as `nu` or zero diffusivity.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `nu <= 0` or `d <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::schmidt;
/// // Illustrative SI test numbers, not material property data.
/// let value = schmidt(2.0_f64, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`lewis`] uses thermal diffusivity; [`crate::prandtl`] compares momentum and heat diffusion.
pub fn schmidt<T: Float>(nu: T, d: T) -> Result<T, Error> {
    let nu = check("nu", nu, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[nu], &[d])
}

/// The Sherwood number `Sh = hm l / d`: mass transfer coefficient `hm` (N), length `l` (P),
/// mass diffusivity `d` (P).
///
/// # Usage
///
/// Compare boundary mass transfer with diffusion; use [`mass_peclet`] for bulk advection.
/// In SI, mass transfer coefficient `hm` is in m/s, `l` in m, and `d` in m²/s.
/// All inputs must be finite: `hm >= 0`, `l > 0`, `d > 0`.
/// Use a transfer coefficient in speed units, not a mass flux; zero `hm` gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `hm < 0`, `l <= 0`, or `d <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::sherwood;
/// // Illustrative SI test numbers, not material property data.
/// let value = sherwood(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`mass_peclet`] uses bulk speed; [`crate::nusselt`] is the heat transfer analogue.
pub fn sherwood<T: Float>(hm: T, l: T, d: T) -> Result<T, Error> {
    let hm = check("hm", hm, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[hm, l], &[d])
}

/// The Lewis number `Le = alpha / d`: thermal diffusivity `alpha` (P), mass diffusivity `d` (P).
///
/// # Usage
///
/// Compare thermal diffusion with mass diffusion; use [`schmidt`] for momentum diffusion.
/// In SI, thermal diffusivity `alpha` and mass diffusivity `d` are both in m²/s.
/// Both inputs must be finite and strictly positive.
/// Use thermal diffusivity, not conductivity; zero mass diffusivity is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `alpha <= 0` or `d <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::lewis;
/// // Illustrative SI test numbers, not material property data.
/// let value = lewis(2.0_f64, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`schmidt`] uses kinematic viscosity; [`crate::prandtl`] compares momentum and heat diffusion.
pub fn lewis<T: Float>(alpha: T, d: T) -> Result<T, Error> {
    let alpha = check("alpha", alpha, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[alpha], &[d])
}

/// The mass transfer Peclet number `Pe_m = v l / d`: speed `v` (N), length `l` (P),
/// mass diffusivity `d` (P).
///
/// # Usage
///
/// Compare mass advection with diffusion; use [`crate::peclet`] for heat transport.
/// In SI, `v` is in m/s, `l` in m, and mass diffusivity `d` in m²/s.
/// All inputs must be finite: `v >= 0`, `l > 0`, `d > 0`.
/// Do not substitute thermal diffusivity for `d`; zero speed gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `v < 0`, `l <= 0`, or `d <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::mass_peclet;
/// // Illustrative SI test numbers, not material property data.
/// let value = mass_peclet(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::peclet`] uses thermal diffusivity; [`sherwood`] uses a boundary transfer coefficient.
pub fn mass_peclet<T: Float>(v: T, l: T, d: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[v, l], &[d])
}
