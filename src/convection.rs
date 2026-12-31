//! Named numbers of free convection and heating by flow: Grashof, Rayleigh, Richardson and Eckert.
//!
//! Status: implemented. Row `HEAT-TRANSFER-AND-CONVECTION`.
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

/// Compares motion caused by a temperature-related density change with resistance to flow. Use it for fluid motion caused by heating.
///
/// The Grashof number `Gr = g beta dt l^3 / nu^2`, computed by the scaled method.
///
/// # Usage
/// Compare thermal buoyancy with viscosity; use [`rayleigh`] to include heat diffusion.
/// In coherent SI units, `g` is m/s², `beta` is K⁻¹, `dt` is K, `l` is m,
/// and `nu` is m²/s. All inputs must be finite; `g`, `l`, `nu` > 0.
/// `beta` and `dt` may have either sign or be zero. Use a temperature difference,
/// not absolute temperature; do not pass dynamic viscosity as `nu`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `g`, `l`, or `nu` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::grashof;
/// let value = grashof(2.0_f64, 0.5, 4.0, 2.0, 2.0).unwrap(); // Test numbers in SI units.
/// assert!((value - (8.0)).abs() <= 16.0 * f64::EPSILON * (8.0_f64).abs());
/// ```
///
/// # See also
/// [`rayleigh`] includes thermal diffusivity; [`richardson`] compares buoyancy with flow inertia.
///
/// # References
/// Method: [docs/methods/convection.md#grashof](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/convection.md#grashof).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::convection::rayleigh`] when heat spreading must also enter the comparison.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Grashof number](https://en.wikipedia.org/wiki/Grashof_number).
pub fn grashof<T: Float>(g: T, beta: T, dt: T, l: T, nu: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let beta = check("beta", beta, Rule::Finite)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    ratio(&[g, beta, dt, l, l, l], &[nu, nu])
}

/// Compares motion caused by heating with the spreading of both heat and motion. Use it to compare natural circulation.
///
/// The Rayleigh number `Ra = g beta dt l^3 / (nu alpha)`, computed by the scaled method.
///
/// # Usage
/// Compare thermal buoyancy with viscous and thermal diffusion; use [`grashof`]
/// when only viscous diffusion is relevant. In coherent SI units, `g` is m/s²,
/// `beta` is K⁻¹, `dt` is K, `l` is m, and `nu`, `alpha` are m²/s.
/// All inputs must be finite; `g`, `l`, `nu`, `alpha` > 0; `beta`, `dt` may have
/// either sign or be zero. Use a temperature difference, not absolute temperature.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `g`, `l`, `nu`, or `alpha` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::rayleigh;
/// let value = rayleigh(2.0_f64, 0.5, 4.0, 2.0, 2.0, 1.0).unwrap(); // Test numbers in SI units.
/// assert!((value - (16.0)).abs() <= 16.0 * f64::EPSILON * (16.0_f64).abs());
/// ```
///
/// # See also
/// [`grashof`] omits thermal diffusion; [`crate::prandtl`] gives the ratio relating Ra to Gr.
///
/// # References
/// Method: [docs/methods/convection.md#rayleigh](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/convection.md#rayleigh).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::convection::grashof`] and [`crate::heat::prandtl`], whose product gives this definition when the material inputs agree.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Rayleigh number](https://en.wikipedia.org/wiki/Rayleigh_number).
pub fn rayleigh<T: Float>(g: T, beta: T, dt: T, l: T, nu: T, alpha: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let beta = check("beta", beta, Rule::Finite)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    let alpha = check("alpha", alpha, Rule::Positive)?;
    ratio(&[g, beta, dt, l, l, l], &[nu, alpha])
}

/// Compares motion caused by heating with motion supplied by a flow. Use it when both effects can move the fluid.
///
/// The Richardson number `Ri = g beta dt l / v^2`, computed by the scaled method.
///
/// # Usage
/// Compare thermal buoyancy with flow inertia; use [`grashof`] for viscous effects.
/// In coherent SI units, `g` is m/s², `beta` is K⁻¹, `dt` is K, `l` is m,
/// and `v` is m/s. All inputs must be finite; `g`, `l`, `v` > 0.
/// `beta` and `dt` may have either sign or be zero. Zero speed is invalid;
/// use a temperature difference, not absolute temperature.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `g`, `l`, or `v` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::richardson;
/// let value = richardson(2.0_f64, 0.5, 4.0, 2.0, 2.0).unwrap(); // Test numbers in SI units.
/// assert!((value - (2.0)).abs() <= 16.0 * f64::EPSILON * (2.0_f64).abs());
/// ```
///
/// # See also
/// [`grashof`] compares buoyancy with viscosity; [`crate::froude`] uses gravity without thermal expansion.
///
/// # References
/// Method: [docs/methods/convection.md#richardson](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/convection.md#richardson).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::convection::grashof`] to compare the same buoyancy with viscosity instead.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Richardson number](https://en.wikipedia.org/wiki/Richardson_number).
pub fn richardson<T: Float>(g: T, beta: T, dt: T, l: T, v: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let beta = check("beta", beta, Rule::Finite)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l = check("l", l, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[g, beta, dt, l], &[v, v])
}

/// Compares energy of flow motion with heat from a temperature difference. Use it to judge the role of flow energy in heating.
///
/// The Eckert number `Ec = v^2 / (cp dt)`, computed by the scaled method.
///
/// # Usage
/// Compare kinetic energy with sensible heat; use [`richardson`] for thermal buoyancy.
/// In coherent SI units, `v` is m/s, `cp` is J/(kg K), and `dt` is K.
/// All inputs must be finite; `v` >= 0, `cp` > 0, and `dt` != 0 with either sign.
/// Zero speed is valid, but zero temperature difference is not. Use a temperature
/// difference, not absolute temperature.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `v` < 0, `cp` <= 0, or `dt` = 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::eckert;
/// let value = eckert(2.0_f64, 2.0, 4.0).unwrap(); // Test numbers in SI units.
/// assert!((value - (0.5)).abs() <= 16.0 * f64::EPSILON * (0.5_f64).abs());
/// ```
///
/// # See also
/// [`richardson`] measures thermal buoyancy; [`crate::stanton`] measures heat transfer relative to flow.
///
/// # References
/// Method: [docs/methods/convection.md#eckert](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/convection.md#eckert).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::prandtl`] for a separate comparison of momentum and heat spreading.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Eckert number](https://en.wikipedia.org/wiki/Eckert_number).
pub fn eckert<T: Float>(v: T, cp: T, dt: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let cp = check("cp", cp, Rule::Positive)?;
    let dt = check("dt", dt, Rule::Finite)?;
    if dt.abs() <= T::ZERO {
        return Err(invalid("dt", "must not be 0"));
    }
    ratio(&[v, v], &[cp, dt])
}

// Analytic uncertainty forms; powers are doubled for half-integer exponents.
crate::uncertain::uncertain_functions!(grashof, grashof_u, grashof_propagate, 5; g: 2, 'P'; beta: 2, 'F'; dt: 2, 'F'; l: 6, 'P'; nu: -4, 'P');
crate::uncertain::uncertain_functions!(rayleigh, rayleigh_u, rayleigh_propagate, 6; g: 2, 'P'; beta: 2, 'F'; dt: 2, 'F'; l: 6, 'P'; nu: -2, 'P'; alpha: -2, 'P');
crate::uncertain::uncertain_functions!(richardson, richardson_u, richardson_propagate, 5; g: 2, 'P'; beta: 2, 'F'; dt: 2, 'F'; l: 2, 'P'; v: -4, 'P');
crate::uncertain::uncertain_functions!(eckert, eckert_u, eckert_propagate, 3; v: 4, 'N'; cp: -2, 'P'; dt: -2, 'Z');

#[rustfmt::skip]
#[path = "generated/convection.rs"]
mod forms;
pub use forms::*;
