//! Named numbers of mass transfer, advection, diffusion and first-order reaction.
//!
//! Status: implemented. Each argument is checked in signature order before the scaled
//! product is evaluated. Arguments use one coherent unit system; no units are converted.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/mass.yaml` | `schmidt`, `sherwood`, `lewis`, `mass_peclet` | `values.tsv schmidt`, ... |
//! | `spec/mass2.yaml` | `damkohler`, `thiele_modulus`, `mass_stanton`, `mass_biot` | `mass2.tsv`, ... |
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
//! damkohler: k N, l P, v P; ratio(&[k, l], &[v])
//! thiele_modulus: l N, k N, d P; sqrt_ratio(&[l, l, k], &[d])
//! mass_stanton: hm N, v P; ratio(&[hm], &[v])
//! mass_biot: hm N, l P, d P; ratio(&[hm, l], &[d])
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
use crate::scaled::{ratio, sqrt_ratio};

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

/// The first-order Damköhler number `Da = k l / v`.
/// # Usage
/// Compare a first-order reaction rate with advection: `k` is the rate constant (1/s),
/// `l` the characteristic length (m), and `v` the speed (m/s) in coherent SI units.
/// Finite inputs: `k >= 0`, `l > 0`, `v > 0`; zero `k` gives zero.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means the result overflows the float type.
/// # Examples
/// ```
/// use ricemath_dimensional::mass::damkohler;
/// assert_eq!(damkohler(2.0_f64, 4.0, 1.0).unwrap().to_bits(), 8.0_f64.to_bits());
/// ```
/// # See also
/// [`thiele_modulus`] compares first-order reaction with diffusion.
pub fn damkohler<T: Float>(k: T, l: T, v: T) -> Result<T, Error> {
    let k = check("k", k, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[k, l], &[v])
}

/// The first-order Thiele modulus `phi = l sqrt(k / d)`.
/// # Usage
/// Compare first-order reaction with internal diffusion: characteristic length `l` (m),
/// rate constant `k` (1/s), effective diffusivity `d` (m²/s) in coherent SI units.
/// All inputs must be finite, with `l >= 0`, `k >= 0`, `d > 0`; zero `l` or `k` gives zero.
/// The characteristic length convention is supplied by the caller.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means the result overflows the float type.
/// # Examples
/// ```
/// use ricemath_dimensional::mass::thiele_modulus;
/// assert_eq!(thiele_modulus(2.0_f64, 4.0, 1.0).unwrap().to_bits(), 4.0_f64.to_bits());
/// ```
/// # See also
/// [`damkohler`] compares first-order reaction with advection.
pub fn thiele_modulus<T: Float>(l: T, k: T, d: T) -> Result<T, Error> {
    let l = check("l", l, Rule::NonNegative)?;
    let k = check("k", k, Rule::NonNegative)?;
    let d = check("d", d, Rule::Positive)?;
    sqrt_ratio(&[l, l, k], &[d])
}

/// The mass transfer Stanton number `St_m = hm / v`.
/// # Usage
/// Compare boundary mass transfer with advection, including first-order reaction models.
/// Transfer coefficient `hm` and speed `v` use coherent speed units (m/s in SI).
/// Both inputs must be finite, with `hm >= 0`, `v > 0`; zero `hm` gives zero.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means the result overflows the float type.
/// # Examples
/// ```
/// use ricemath_dimensional::mass::mass_stanton;
/// assert_eq!(mass_stanton(2.0_f64, 4.0).unwrap().to_bits(), 0.5_f64.to_bits());
/// ```
/// # See also
/// [`sherwood`] compares boundary transfer with diffusion.
pub fn mass_stanton<T: Float>(hm: T, v: T) -> Result<T, Error> {
    let hm = check("hm", hm, Rule::NonNegative)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[hm], &[v])
}

/// The mass transfer Biot number `Bi_m = hm l / d`.
/// # Usage
/// Compare boundary transfer with diffusion in a solid, including first-order reaction models.
/// Use transfer coefficient `hm` (m/s), length `l` (m), and solid diffusivity `d` (m²/s)
/// in coherent SI units. All inputs must be finite: `hm >= 0`, `l > 0`, `d > 0`.
/// Zero `hm` gives zero; use the diffusivity in the solid for this convention.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means the result overflows the float type.
/// # Examples
/// ```
/// use ricemath_dimensional::mass::mass_biot;
/// assert_eq!(mass_biot(3.0_f64, 2.0, 4.0).unwrap().to_bits(), 1.5_f64.to_bits());
/// ```
/// # See also
/// [`sherwood`] has the same formula with the boundary mass diffusivity convention.
pub fn mass_biot<T: Float>(hm: T, l: T, d: T) -> Result<T, Error> {
    let hm = check("hm", hm, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let d = check("d", d, Rule::Positive)?;
    ratio(&[hm, l], &[d])
}
