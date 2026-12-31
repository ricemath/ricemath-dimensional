//! Named numbers of flow: Reynolds, Mach, Froude and Euler.
//!
//! Status: implemented (seed). The model for the float rows: the input rules, the scaled
//! method, the docs and the tests.
//!
//! Every function checks its arguments in the order of the signature with the rules of
//! design point G4 (`PLAN.md`): `P` finite and greater than 0, `N` finite and not negative,
//! `F` finite. Then it computes the value with the scaled product of powers (design point G5,
//! `crate::scaled`): no intermediate value overflows or underflows, so a value that is finite
//! in the type is found even when a plain product of the factors would overflow. A value that
//! is not finite in the type is `Error::NoValue`.
//!
//! The arguments are in one coherent system of units (for example SI: kg/m^3, m/s, m, Pa s);
//! the crate does not convert units.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/flow.yaml` | `reynolds`, `reynolds_kinematic`, `mach`, `froude`, `euler` | `values.tsv reynolds`, ... |

use crate::error::{Error, Rule, check};
use crate::float::Float;
use crate::scaled::{ratio, sqrt_ratio};

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it to compare flows when you know dynamic viscosity.
///
/// The Reynolds number `Re = rho v l / mu`: density `rho` (P), speed `v` (N), length `l` (P),
/// dynamic viscosity `mu` (P).
///
/// # Usage
/// Compare inertia with viscosity using dynamic viscosity; use [`reynolds_kinematic`]
/// when kinematic viscosity is known. In coherent SI units, `rho` is kg/m³,
/// `v` is m/s, `l` is m, and `mu` is Pa s. All inputs must be finite;
/// `rho`, `l`, `mu` > 0 and `v` >= 0. Do not substitute kinematic viscosity.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `rho`, `l`, or `mu` <= 0, or `v` < 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::reynolds;
/// let value = reynolds(998.2_f64, 1.5, 0.05, 1.002e-3).unwrap(); // Test numbers in SI units.
/// assert!((value - (74_715.568_862_275_45)).abs() <= 16.0 * f64::EPSILON * (74_715.568_862_275_45_f64).abs());
/// ```
///
/// # See also
/// [`reynolds_kinematic`] uses kinematic viscosity; [`mach`] compares speed with sound.
///
/// # References
/// Method: [docs/methods/flow.md#reynolds](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/flow.md#reynolds).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds_kinematic`] instead when viscosity is already divided by density.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number).
pub fn reynolds<T: Float>(rho: T, v: T, l: T, mu: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let mu = check("mu", mu, Rule::Positive)?;
    ratio(&[rho, v, l], &[mu])
}

/// Compares the tendency of a flow to keep moving with its resistance to flow. Use it when you know kinematic viscosity.
///
/// The Reynolds number from the kinematic viscosity, `Re = v l / nu`: speed `v` (N), length
/// `l` (P), kinematic viscosity `nu` (P).
///
/// # Usage
/// Compute Reynolds number from kinematic viscosity; use [`reynolds`] for density
/// and dynamic viscosity. In coherent SI units, `v` is m/s, `l` is m, and `nu`
/// is m²/s. All inputs must be finite; `v` >= 0 and `l`, `nu` > 0.
/// Do not pass dynamic viscosity in Pa s as `nu`; zero speed is valid.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `v` < 0, or `l` or `nu` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::reynolds_kinematic;
/// let value = reynolds_kinematic(1.5_f64, 0.05, 1.0e-6).unwrap(); // Test numbers in SI units.
/// assert!((value - (75_000.0)).abs() <= 16.0 * f64::EPSILON * (75_000.0_f64).abs());
/// ```
///
/// # See also
/// [`reynolds`] uses dynamic viscosity and density; [`froude`] compares inertia with gravity.
///
/// # References
/// Method: [docs/methods/flow.md#reynolds_kinematic](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/flow.md#reynolds_kinematic).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] instead when you have density and dynamic viscosity.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number).
pub fn reynolds_kinematic<T: Float>(v: T, l: T, nu: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    ratio(&[v, l], &[nu])
}

/// Compares the speed of a flow with the speed of sound. Use it to check how fast the flow is relative to sound.
///
/// The Mach number `Ma = v / c`: speed `v` (N), speed of sound `c` (P).
///
/// # Usage
/// Compare flow speed with sound speed; use [`froude`] for gravity effects.
/// Use one coherent unit system, such as m/s for both `v` and `c`.
/// Both inputs must be finite; `v` >= 0 and `c` > 0.
/// Zero flow speed is valid; zero sound speed and mixed speed units are not.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `v` < 0 or `c` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::mach;
/// let value = mach(170.0_f64, 340.0).unwrap(); // Test numbers in SI units.
/// assert!((value - (0.5)).abs() <= 16.0 * f64::EPSILON * (0.5_f64).abs());
/// ```
///
/// # See also
/// [`froude`] uses gravity and length; [`reynolds`] measures viscous effects.
///
/// # References
/// Method: [docs/methods/flow.md#mach](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/flow.md#mach).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::forces::cauchy`] when pressure-induced compression is expressed through a bulk modulus.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Mach number](https://en.wikipedia.org/wiki/Mach_number).
pub fn mach<T: Float>(v: T, c: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let c = check("c", c, Rule::Positive)?;
    ratio(&[v], &[c])
}

/// Compares flow motion with the effect of gravity. Use it to compare flows with a free surface.
///
/// The Froude number `Fr = v / sqrt(g l)`: speed `v` (N), acceleration of gravity `g` (P),
/// length `l` (P). Computed as `sqrt(v v / (g l))` by the scaled method.
///
/// # Usage
/// Compare flow inertia with gravity; use [`mach`] to compare speed with sound.
/// In coherent SI units, `v` is m/s, `g` is m/s², and `l` is m.
/// All inputs must be finite; `v` >= 0 and `g`, `l` > 0.
/// Supply gravity explicitly; zero gravity or zero length is invalid.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `v` < 0, or `g` or `l` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::froude;
/// let value = froude(3.0_f64, 2.0, 4.5).unwrap(); // Test numbers in SI units.
/// assert!((value - (1.0)).abs() <= 16.0 * f64::EPSILON * (1.0_f64).abs());
/// ```
///
/// # See also
/// [`mach`] uses sound speed; [`crate::richardson`] includes thermal buoyancy.
///
/// # References
/// Method: [docs/methods/flow.md#froude](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/flow.md#froude).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::pi::prototype_value`] with matching Froude group powers to find a corresponding model or full-size speed.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Froude number](https://en.wikipedia.org/wiki/Froude_number).
pub fn froude<T: Float>(v: T, g: T, l: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let g = check("g", g, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    sqrt_ratio(&[v, v], &[g, l])
}

/// Compares a pressure difference with the effect of flow motion. Use it to compare pressure changes in flows of different sizes.
///
/// The Euler number `Eu = dp / (rho v^2)`: pressure difference `dp` (F, any sign), density
/// `rho` (P), speed `v` (P).
///
/// # Usage
/// Compare a pressure difference with inertial pressure; use [`reynolds`] for viscosity.
/// In coherent SI units, `dp` is Pa, `rho` is kg/m³, and `v` is m/s.
/// All inputs must be finite; `dp` may have either sign, and `rho`, `v` > 0.
/// Use a pressure difference, not absolute pressure; zero speed is invalid.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules
/// apply to both types. No unit conversion is performed.
///
/// # Errors
/// [`Error::InvalidInput`] for any nonfinite input, or `rho` or `v` <= 0,
/// naming the first invalid argument in signature order.
/// [`Error::NoValue`] if the result overflows the chosen float type.
///
/// # Examples
/// ```
/// use ricemath_dimensional::euler;
/// let value = euler(-8.0_f64, 2.0, 2.0).unwrap(); // Test numbers in SI units.
/// assert!((value - (-1.0)).abs() <= 16.0 * f64::EPSILON * (-1.0_f64).abs());
/// ```
///
/// # See also
/// [`reynolds`] compares inertia with viscosity; [`froude`] compares inertia with gravity.
///
/// # References
/// Method: [docs/methods/flow.md#euler](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/flow.md#euler).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] alongside this pressure comparison to describe viscous effects.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Euler number](https://en.wikipedia.org/wiki/Euler_number_(physics)).
pub fn euler<T: Float>(dp: T, rho: T, v: T) -> Result<T, Error> {
    let dp = check("dp", dp, Rule::Finite)?;
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[dp], &[rho, v, v])
}

#[rustfmt::skip]
#[path = "generated/flow.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{euler, froude, mach, reynolds, reynolds_kinematic};
    use crate::Error;

    fn name<T>(r: Result<T, Error>) -> &'static str {
        match r.map(|_| ()) {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "none",
        }
    }

    #[test]
    fn input_rules_in_signature_order() {
        assert_eq!(name(reynolds(f64::NAN, -1.0, 0.0, 0.0)), "rho");
        assert_eq!(name(reynolds(1.0, -1.0, 0.0, 0.0)), "v");
        assert_eq!(name(reynolds(1.0, 0.0, 0.0, 0.0)), "l");
        assert_eq!(name(reynolds(1.0, 0.0, 1.0, 0.0)), "mu");
        assert_eq!(name(reynolds_kinematic(1.0_f32, 1.0, f32::INFINITY)), "nu");
        assert_eq!(name(mach(1.0_f64, -0.0)), "c");
        assert_eq!(name(froude(1.0_f64, 1.0, f64::NAN)), "l");
        assert_eq!(name(euler(f64::INFINITY, 1.0, 1.0)), "dp");
        assert_eq!(name(euler(1.0_f64, 1.0, 0.0)), "v");
    }

    #[test]
    fn exact_values_and_signs() {
        assert_eq!(
            mach(170.0_f64, 340.0).map(f64::to_bits),
            Ok(0.5_f64.to_bits())
        );
        assert_eq!(
            euler(-8.0_f64, 2.0, 2.0).map(f64::to_bits),
            Ok((-1.0_f64).to_bits())
        );
        assert_eq!(reynolds(1.0_f64, 0.0, 1.0, 1.0).map(f64::to_bits), Ok(0));
        assert!(matches!(
            reynolds(1e30_f32, 1e30, 1.0, 1e-30),
            Err(Error::NoValue { .. })
        ));
    }
}

// Analytic uncertainty forms; powers are doubled for half-integer exponents.
crate::uncertain::uncertain_functions!(reynolds, reynolds_u, reynolds_propagate, 4; rho: 2, 'P'; v: 2, 'N'; l: 2, 'P'; mu: -2, 'P');
crate::uncertain::uncertain_functions!(reynolds_kinematic, reynolds_kinematic_u, reynolds_kinematic_propagate, 3; v: 2, 'N'; l: 2, 'P'; nu: -2, 'P');
crate::uncertain::uncertain_functions!(mach, mach_u, mach_propagate, 2; v: 2, 'N'; c: -2, 'P');
crate::uncertain::uncertain_functions!(froude, froude_u, froude_propagate, 3; v: 2, 'N'; g: -1, 'P'; l: -1, 'P');
crate::uncertain::uncertain_functions!(euler, euler_u, euler_propagate, 3; dp: 2, 'F'; rho: -2, 'P'; v: -4, 'P');
