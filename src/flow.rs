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

/// The Reynolds number `Re = rho v l / mu`: density `rho` (P), speed `v` (N), length `l` (P),
/// dynamic viscosity `mu` (P).
///
/// ```
/// use ricemath_dimensional::flow::reynolds;
/// // Test numbers: water-like fluid in a 5 cm pipe.
/// let re = reynolds(998.2_f64, 1.5, 0.05, 1.002e-3).unwrap();
/// assert!((re - 74_715.568_862_275_45).abs() < 1e-9);
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn reynolds<T: Float>(rho: T, v: T, l: T, mu: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let mu = check("mu", mu, Rule::Positive)?;
    ratio(&[rho, v, l], &[mu])
}

/// The Reynolds number from the kinematic viscosity, `Re = v l / nu`: speed `v` (N), length
/// `l` (P), kinematic viscosity `nu` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn reynolds_kinematic<T: Float>(v: T, l: T, nu: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    ratio(&[v, l], &[nu])
}

/// The Mach number `Ma = v / c`: speed `v` (N), speed of sound `c` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn mach<T: Float>(v: T, c: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let c = check("c", c, Rule::Positive)?;
    ratio(&[v], &[c])
}

/// The Froude number `Fr = v / sqrt(g l)`: speed `v` (N), acceleration of gravity `g` (P),
/// length `l` (P). Computed as `sqrt(v v / (g l))` by the scaled method.
///
/// ```
/// use ricemath_dimensional::flow::froude;
/// let fr = froude(3.0_f64, 2.0, 4.5).unwrap(); // 3 / sqrt(9)
/// assert!((fr - 1.0).abs() <= 2.0 * f64::EPSILON);
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn froude<T: Float>(v: T, g: T, l: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let g = check("g", g, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    sqrt_ratio(&[v, v], &[g, l])
}

/// The Euler number `Eu = dp / (rho v^2)`: pressure difference `dp` (F, any sign), density
/// `rho` (P), speed `v` (P).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the value is not finite in the type.
pub fn euler<T: Float>(dp: T, rho: T, v: T) -> Result<T, Error> {
    let dp = check("dp", dp, Rule::Finite)?;
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[dp], &[rho, v, v])
}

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
