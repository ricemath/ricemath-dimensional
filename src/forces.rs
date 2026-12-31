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
use crate::scaled::{ratio, sqrt_ratio};

/// Compares the rate of a repeated motion with the time for flow to pass a length. Use it to compare pulsing flows or repeated shedding behind an object.
///
/// The Strouhal number `Sr = f l / v`.
///
/// # Usage
///
/// Compare an oscillation frequency with the flow transit rate; use [`crate::weber`]
/// for inertia versus surface tension instead. In SI, `f` is in Hz, `l` in m, `v` in m/s.
/// All inputs must be finite: `f >= 0`, `l > 0`, `v > 0`.
/// Use frequency in cycles per second, not angular frequency; zero speed is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `f < 0`, `l <= 0`, or `v <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::strouhal;
/// // Illustrative SI test numbers, not material property data.
/// let value = strouhal(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::weber`] compares inertia with surface tension; [`crate::reynolds`] with viscosity.
///
/// # References
/// Method: [docs/methods/forces.md#strouhal](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#strouhal).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] to compare the flow conditions that accompany this repeated motion.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Strouhal number](https://en.wikipedia.org/wiki/Strouhal_number).
pub fn strouhal<T: Float>(f: T, l: T, v: T) -> Result<T, Error> {
    let f = check("f", f, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    ratio(&[f, l], &[v])
}

/// Compares the distance a molecule travels between collisions with the size of a passage. Use it to judge whether individual molecular motion matters.
///
/// The Knudsen number `Kn = lambda / l`.
///
/// # Usage
///
/// Compare a molecular mean free path with a characteristic length; use [`crate::reynolds`]
/// for inertia versus viscosity instead. In SI, `lambda` and `l` are in m.
/// Both inputs must be finite and strictly positive.
/// Do not mix length units or pass zero mean free path.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `lambda <= 0` or `l <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::knudsen;
/// // Illustrative SI test numbers, not material property data.
/// let value = knudsen(2.0_f64, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 0.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::reynolds`] compares inertial and viscous effects.
///
/// # References
/// Method: [docs/methods/forces.md#knudsen](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#knudsen).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] for a separate comparison of flow motion and viscosity.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Knudsen number](https://en.wikipedia.org/wiki/Knudsen_number).
pub fn knudsen<T: Float>(lambda: T, l: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[lambda], &[l])
}

/// Compares flow motion with the force that holds a liquid surface together. Use it to compare drops, bubbles or sprays.
///
/// The Weber number `We = rho v^2 l / sigma`.
///
/// # Usage
///
/// Compare inertia with surface tension; use [`capillary`] for viscous effects instead.
/// In SI, `rho` is in kg/m³, `v` in m/s, `l` in m, and `sigma` in N/m.
/// All inputs must be finite: `rho > 0`, `v >= 0`, `l > 0`, `sigma > 0`.
/// Pass speed, not speed squared; zero speed gives zero but zero surface tension is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `rho <= 0`, `v < 0`, `l <= 0`, or `sigma <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::weber;
/// // Illustrative SI test numbers, not material property data.
/// let value = weber(3.0_f64, 2.0, 4.0, 2.0).unwrap();
/// assert_eq!(value.to_bits(), 24.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`capillary`] uses viscosity; [`bond`] uses gravity rather than inertia.
///
/// # References
/// Method: [docs/methods/forces.md#weber](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#weber).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::forces::capillary`] for viscous effects and [`crate::forces::bond`] for gravity effects on the same surface.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Weber number](https://en.wikipedia.org/wiki/Weber_number).
pub fn weber<T: Float>(rho: T, v: T, l: T, sigma: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[rho, v, v, l], &[sigma])
}

/// Compares resistance to flow with the force that holds a liquid surface together. Use it when a moving fluid has a free surface.
///
/// The capillary number `Ca = mu v / sigma`.
///
/// # Usage
///
/// Compare viscous effects with surface tension; use [`weber`] for inertia instead.
/// In SI, dynamic viscosity `mu` is in Pa·s, `v` in m/s, and `sigma` in N/m.
/// All inputs must be finite: `mu > 0`, `v >= 0`, `sigma > 0`.
/// Do not substitute kinematic viscosity for `mu`; zero speed gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `mu <= 0`, `v < 0`, or `sigma <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::capillary;
/// // Illustrative SI test numbers, not material property data.
/// let value = capillary(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`weber`] uses inertia; [`bond`] uses gravity rather than viscosity.
///
/// # References
/// Method: [docs/methods/forces.md#capillary](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#capillary).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::forces::weber`] when inertia supplies the competing effect instead.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Capillary number](https://en.wikipedia.org/wiki/Capillary_number).
pub fn capillary<T: Float>(mu: T, v: T, sigma: T) -> Result<T, Error> {
    let mu = check("mu", mu, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[mu, v], &[sigma])
}

/// Compares the effect of gravity with the force that holds a liquid surface together. Use it to compare the shapes of drops or bubbles.
///
/// The Bond number `Bo = drho g l^2 / sigma`.
///
/// # Usage
///
/// Compare gravity with surface tension; use [`weber`] for flow inertia instead.
/// In SI, `drho` is in kg/m³, `g` in m/s², `l` in m, and `sigma` in N/m.
/// All inputs must be finite: `drho` has any sign, `g > 0`, `l > 0`, `sigma > 0`.
/// Pass the density difference, not one density; its sign is preserved and zero gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `g <= 0`, `l <= 0`, or `sigma <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::bond;
/// // Illustrative SI test numbers, not material property data.
/// let value = bond(3.0_f64, 2.0, 4.0, 2.0).unwrap();
/// assert_eq!(value.to_bits(), 48.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`weber`] compares inertia with surface tension; [`capillary`] compares viscosity.
///
/// # References
/// Method: [docs/methods/forces.md#bond](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#bond).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::forces::weber`] for motion-driven surface deformation.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Bond number](https://en.wikipedia.org/wiki/Bond_number).
pub fn bond<T: Float>(drho: T, g: T, l: T, sigma: T) -> Result<T, Error> {
    let drho = check("drho", drho, Rule::Finite)?;
    let g = check("g", g, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[drho, g, l, l], &[sigma])
}

/// Compares the force from a density difference with resistance to flow. Use it to compare particles or bubbles moving under gravity.
///
/// The Archimedes number `Ar = rho drho g l^3 / mu^2`.
/// # Usage
/// Compare buoyancy with viscous forces. `rho` and `drho` are density and signed density difference.
/// Use coherent units. All inputs must be finite: `rho > 0, drho any sign, g > 0, l > 0, mu > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::archimedes(1.0_f64, 1.0, 1.0, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`galilei`] compares related effects.
///
/// # References
/// Method: [docs/methods/forces.md#archimedes](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#archimedes).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::forces::galilei`] when your inputs use kinematic viscosity and no density difference.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Archimedes number](https://en.wikipedia.org/wiki/Archimedes_number).
pub fn archimedes<T: Float>(rho: T, drho: T, g: T, l: T, mu: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let drho = check("drho", drho, Rule::Finite)?;
    let g = check("g", g, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    let mu = check("mu", mu, Rule::Positive)?;
    ratio(&[rho, drho, g, l, l, l], &[mu, mu])
}
/// Compares the effect of gravity with resistance to flow. Use it when you know a length and kinematic viscosity.
///
/// The Galilei number `Ga = g l^3 / nu^2`.
/// # Usage
/// Compare gravity with viscosity. `nu` is kinematic viscosity; this definition is not square-rooted.
/// Use coherent units. All inputs must be finite: `g > 0, l > 0, nu > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::galilei(1.0_f64, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`archimedes`] compares related effects.
///
/// # References
/// Method: [docs/methods/forces.md#galilei](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#galilei).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::forces::archimedes`] for a definition that also includes a signed density difference.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Galilei number](https://en.wikipedia.org/wiki/Galilei_number).
pub fn galilei<T: Float>(g: T, l: T, nu: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    let nu = check("nu", nu, Rule::Positive)?;
    ratio(&[g, l, l, l], &[nu, nu])
}
/// Combines the effects of gravity, resistance to flow and liquid surface forces. Use it to compare the conditions around drops or bubbles.
///
/// The Morton number `Mo = g mu^4 drho / (rho^2 sigma^3)`.
/// # Usage
/// Compare gravity, viscosity and surface tension. `drho` is a signed density difference.
/// Use coherent units. All inputs must be finite: `g > 0, mu >= 0, drho any sign, rho > 0, sigma > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::morton(1.0_f64, 1.0, 1.0, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`bond`] compares related effects.
///
/// # References
/// Method: [docs/methods/forces.md#morton](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#morton).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::forces::bond`] to include a chosen drop length and [`crate::forces::weber`] to include speed.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Morton number](https://en.wikipedia.org/wiki/Morton_number).
pub fn morton<T: Float>(g: T, mu: T, drho: T, rho: T, sigma: T) -> Result<T, Error> {
    let g = check("g", g, Rule::Positive)?;
    let mu = check("mu", mu, Rule::NonNegative)?;
    let drho = check("drho", drho, Rule::Finite)?;
    let rho = check("rho", rho, Rule::Positive)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    ratio(&[g, mu, mu, mu, mu, drho], &[rho, rho, sigma, sigma, sigma])
}
/// Compares resistance to flow with motion and liquid surface forces. Use it to compare the breakup of drops or jets.
///
/// The Ohnesorge number `Oh = mu / sqrt(rho sigma l)`.
/// # Usage
/// Compare viscosity with inertia and surface tension. `mu` is dynamic viscosity.
/// Use coherent units. All inputs must be finite: `mu >= 0, rho > 0, sigma > 0, l > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::ohnesorge(1.0_f64, 1.0, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`morton`] compares related effects.
///
/// # References
/// Method: [docs/methods/forces.md#ohnesorge](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#ohnesorge).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::forces::weber`] and [`crate::flow::reynolds`] when speed is also known.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Ohnesorge number](https://en.wikipedia.org/wiki/Ohnesorge_number).
pub fn ohnesorge<T: Float>(mu: T, rho: T, sigma: T, l: T) -> Result<T, Error> {
    let mu = check("mu", mu, Rule::NonNegative)?;
    let rho = check("rho", rho, Rule::Positive)?;
    let sigma = check("sigma", sigma, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    sqrt_ratio(&[mu, mu], &[rho, sigma, l])
}
/// Measures the effect of a bend on flow in a curved pipe. Use it when you know both the pipe diameter and the coil diameter.
///
/// The Dean number `De = (rho v d / mu) sqrt(d / dc)`.
/// # Usage
/// Compare curved-pipe flow with viscous effects. `d` is pipe diameter; `dc` is coil diameter, not radius.
/// Use coherent units. All inputs must be finite: `rho > 0, v >= 0, d > 0, mu > 0, dc > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::dean(1.0_f64, 1.0, 1.0, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`crate::flow::reynolds`] compares related effects.
///
/// # References
/// Method: [docs/methods/forces.md#dean](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#dean).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] with length equal to passage diameter for the corresponding comparison without curvature.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Dean number](https://en.wikipedia.org/wiki/Dean_number).
pub fn dean<T: Float>(rho: T, v: T, d: T, mu: T, dc: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let d = check("d", d, Rule::Positive)?;
    let mu = check("mu", mu, Rule::Positive)?;
    let dc = check("dc", dc, Rule::Positive)?;
    sqrt_ratio(&[rho, rho, v, v, d, d, d], &[mu, mu, dc])
}
/// Compares flow motion with the turning effect of rotation. Use it to compare flows in rotating systems.
///
/// The Rossby number `Ro = v / (f l)`.
/// # Usage
/// Compare inertia with the Coriolis force. `f` is the Coriolis parameter in rad/s (`f`, not `2 Omega`).
/// Use coherent units. All inputs must be finite: `v >= 0, f > 0, l > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::rossby(1.0_f64, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`ekman`] compares viscous effects with rotation.
///
/// # References
/// Method: [docs/methods/forces.md#rossby](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#rossby).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::forces::ekman`] to compare viscosity with rotation at the same length.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Rossby number](https://en.wikipedia.org/wiki/Rossby_number).
pub fn rossby<T: Float>(v: T, f: T, l: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let f = check("f", f, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[v], &[f, l])
}
/// Compares resistance to flow with the turning effect of rotation. Use it when rotation and viscosity both affect the flow.
///
/// The Ekman number `Ek = nu / (f l^2)`.
/// # Usage
/// Compare viscous force with the Coriolis force. `f` is the Coriolis parameter in rad/s (`f`, not `2 Omega`).
/// Use coherent units. All inputs must be finite: `nu >= 0, f > 0, l > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::ekman(1.0_f64, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`rossby`] compares inertia with rotation.
///
/// # References
/// Method: [docs/methods/forces.md#ekman](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#ekman).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::forces::rossby`] alongside it when flow speed is available.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Ekman number](https://en.wikipedia.org/wiki/Ekman_number).
pub fn ekman<T: Float>(nu: T, f: T, l: T) -> Result<T, Error> {
    let nu = check("nu", nu, Rule::NonNegative)?;
    let f = check("f", f, Rule::Positive)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[nu], &[f, l, l])
}
/// Compares flow motion with resistance to compression. Use it when a pressure change can compress the material.
///
/// The Cauchy number `Ca = rho v^2 / K`.
/// # Usage
/// Compare inertia with compressibility. `k_bulk` is the bulk modulus.
/// Use coherent units. All inputs must be finite: `rho > 0, v >= 0, k_bulk > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::cauchy(1.0_f64, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`weber`] compares inertia with surface tension.
///
/// # References
/// Method: [docs/methods/forces.md#cauchy](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#cauchy).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Compare [`crate::flow::mach`] when you know sound speed rather than bulk modulus.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Cauchy number](https://en.wikipedia.org/wiki/Cauchy_number).
pub fn cauchy<T: Float>(rho: T, v: T, k_bulk: T) -> Result<T, Error> {
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::NonNegative)?;
    let k_bulk = check("k_bulk", k_bulk, Rule::Positive)?;
    ratio(&[rho, v, v], &[k_bulk])
}
/// Compares the time a particle needs to adjust its speed with the time for flow to pass an object. Use it to compare how closely particles follow a flow.
///
/// The Stokes number `Stk = tau v / l`.
/// # Usage
/// Compare particle relaxation time with a flow time. `tau` is the particle relaxation time.
/// Use coherent units. All inputs must be finite: `tau >= 0, v >= 0, l > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::stokes_number(1.0_f64, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`rossby`] compares inertia with rotation.
///
/// # References
/// Method: [docs/methods/forces.md#stokes_number](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#stokes_number).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] for the surrounding flow's separate viscosity comparison.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Stokes number](https://en.wikipedia.org/wiki/Stokes_number).
pub fn stokes_number<T: Float>(tau: T, v: T, l: T) -> Result<T, Error> {
    let tau = check("tau", tau, Rule::NonNegative)?;
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[tau, v], &[l])
}
/// Compares magnetic effects with resistance to flow. Use it for an electrically conducting fluid in a magnetic field.
///
/// The Hartmann number `Ha = b l sqrt(sigma_e / mu)`.
/// # Usage
/// Compare electromagnetic force with viscous force. `b` is the magnetic flux density.
/// Use coherent units. All inputs must be finite: `b >= 0, l > 0, sigma_e >= 0, mu > 0`.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first invalid argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// assert!(ricemath_dimensional::forces::hartmann(1.0_f64, 1.0, 1.0, 1.0).is_ok());
/// ```
/// # See also
/// [`ohnesorge`] compares related effects.
///
/// # References
/// Method: [docs/methods/forces.md#hartmann](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/forces.md#hartmann).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::flow::reynolds`] to describe the motion and viscosity comparison in the same flow.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Hartmann number](https://en.wikipedia.org/wiki/Hartmann_number).
pub fn hartmann<T: Float>(b: T, l: T, sigma_e: T, mu: T) -> Result<T, Error> {
    let b = check("b", b, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let sigma_e = check("sigma_e", sigma_e, Rule::NonNegative)?;
    let mu = check("mu", mu, Rule::Positive)?;
    sqrt_ratio(&[b, b, l, l, sigma_e], &[mu])
}

// Analytic uncertainty forms; powers are doubled for half-integer exponents.
crate::uncertain::uncertain_functions!(strouhal, strouhal_u, strouhal_propagate, 3; f: 2, 'N'; l: 2, 'P'; v: -2, 'P');
crate::uncertain::uncertain_functions!(knudsen, knudsen_u, knudsen_propagate, 2; lambda: 2, 'P'; l: -2, 'P');
crate::uncertain::uncertain_functions!(weber, weber_u, weber_propagate, 4; rho: 2, 'P'; v: 4, 'N'; l: 2, 'P'; sigma: -2, 'P');
crate::uncertain::uncertain_functions!(capillary, capillary_u, capillary_propagate, 3; mu: 2, 'P'; v: 2, 'N'; sigma: -2, 'P');
crate::uncertain::uncertain_functions!(bond, bond_u, bond_propagate, 4; drho: 2, 'F'; g: 2, 'P'; l: 4, 'P'; sigma: -2, 'P');
crate::uncertain::uncertain_functions!(archimedes, archimedes_u, archimedes_propagate, 5; rho: 2, 'P'; drho: 2, 'F'; g: 2, 'P'; l: 6, 'P'; mu: -4, 'P');
crate::uncertain::uncertain_functions!(galilei, galilei_u, galilei_propagate, 3; g: 2, 'P'; l: 6, 'P'; nu: -4, 'P');
crate::uncertain::uncertain_functions!(morton, morton_u, morton_propagate, 5; g: 2, 'P'; mu: 8, 'N'; drho: 2, 'F'; rho: -4, 'P'; sigma: -6, 'P');
crate::uncertain::uncertain_functions!(ohnesorge, ohnesorge_u, ohnesorge_propagate, 4; mu: 2, 'N'; rho: -1, 'P'; sigma: -1, 'P'; l: -1, 'P');
crate::uncertain::uncertain_functions!(dean, dean_u, dean_propagate, 5; rho: 2, 'P'; v: 2, 'N'; d: 3, 'P'; mu: -2, 'P'; dc: -1, 'P');
crate::uncertain::uncertain_functions!(rossby, rossby_u, rossby_propagate, 3; v: 2, 'N'; f: -2, 'P'; l: -2, 'P');
crate::uncertain::uncertain_functions!(ekman, ekman_u, ekman_propagate, 3; nu: 2, 'N'; f: -2, 'P'; l: -4, 'P');
crate::uncertain::uncertain_functions!(cauchy, cauchy_u, cauchy_propagate, 3; rho: 2, 'P'; v: 4, 'N'; k_bulk: -2, 'P');
crate::uncertain::uncertain_functions!(stokes_number, stokes_number_u, stokes_number_propagate, 3; tau: 2, 'N'; v: 2, 'N'; l: -2, 'P');
crate::uncertain::uncertain_functions!(hartmann, hartmann_u, hartmann_propagate, 4; b: 2, 'N'; l: 2, 'P'; sigma_e: 1, 'N'; mu: -1, 'P');

#[rustfmt::skip]
#[path = "generated/forces.rs"]
mod forms;
pub use forms::*;
