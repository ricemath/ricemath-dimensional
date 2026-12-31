//! Named numbers of heat transfer: Prandtl, Nusselt, Biot, Peclet, Stanton and Fourier.
//!
//! Status: implemented. Row `HEAT-TRANSFER-AND-CONVECTION`.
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

/// Compares how fast motion spreads with how fast heat spreads. Use it to compare heat transfer in different fluids.
///
/// The Prandtl number `Pr = cp mu / k`, computed by the scaled method.
///
/// # Usage
///
/// Compare momentum diffusivity with thermal diffusivity; use [`crate::schmidt`]
/// for mass diffusion instead. In SI, `cp` is in J/(kg·K), `mu` in Pa·s, `k` in W/(m·K).
/// All inputs must be finite and strictly positive.
/// Use dynamic viscosity, not kinematic viscosity; zero conductivity is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `cp <= 0`, `mu <= 0`, or `k <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::prandtl;
/// // Illustrative SI test numbers, not material property data.
/// let value = prandtl(2.0_f64, 3.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::schmidt`] uses mass diffusivity; [`peclet`] includes flow speed and length.
///
/// # References
/// Method: [docs/methods/heat.md#prandtl](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#prandtl).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::mass::schmidt`] for the analogous substance comparison and [`crate::heat::peclet`] to include flow speed.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Prandtl number](https://en.wikipedia.org/wiki/Prandtl_number).
pub fn prandtl<T: Float>(cp: T, mu: T, k: T) -> Result<T, Error> {
    let cp = check("cp", cp, Rule::Positive)?;
    let mu = check("mu", mu, Rule::Positive)?;
    let k = check("k", k, Rule::Positive)?;
    ratio(&[cp, mu], &[k])
}

/// Compares heat transfer at a surface with conduction through the fluid. Use it to compare cooling or heating by fluid motion.
///
/// The Nusselt number `Nu = h l / k`, computed by the scaled method.
///
/// # Usage
///
/// Compare convective heat transfer with conduction in a fluid; use [`biot`]
/// for conduction in a solid instead. In SI, `h` is in W/(m²·K), `l` in m, `k` in W/(m·K).
/// All inputs must be finite: `h >= 0`, `l > 0`, `k > 0`.
/// Use the fluid conductivity, not the solid conductivity; zero `h` gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `h < 0`, `l <= 0`, or `k <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::nusselt;
/// // Illustrative SI test numbers, not material property data.
/// let value = nusselt(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`biot`] uses solid conductivity; [`stanton`] normalizes by heat capacity flow.
///
/// # References
/// Method: [docs/methods/heat.md#nusselt](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#nusselt).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::biot`] with solid properties for the comparison with conduction inside a body.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Nusselt number](https://en.wikipedia.org/wiki/Nusselt_number).
pub fn nusselt<T: Float>(h: T, l: T, k: T) -> Result<T, Error> {
    let h = check("h", h, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let k = check("k", k, Rule::Positive)?;
    ratio(&[h, l], &[k])
}

/// Compares heat transfer at a surface with conduction inside a solid. Use it to judge how strongly the temperature can vary inside the solid.
///
/// The Biot number `Bi = h l / k`, computed by the scaled method.
///
/// # Usage
///
/// Compare surface heat transfer with conduction inside a solid; use [`nusselt`]
/// for fluid conduction instead. In SI, `h` is in W/(m²·K), `l` in m, `k` in W/(m·K).
/// All inputs must be finite: `h >= 0`, `l > 0`, `k > 0`.
/// Use the solid conductivity, not the fluid conductivity; zero length is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `h < 0`, `l <= 0`, or `k <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::biot;
/// // Illustrative SI test numbers, not material property data.
/// let value = biot(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`nusselt`] uses fluid conductivity; [`fourier`] measures diffusion over time.
///
/// # References
/// Method: [docs/methods/heat.md#biot](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#biot).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::nusselt`] when length and conductivity describe the fluid-side comparison instead.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Biot number](https://en.wikipedia.org/wiki/Biot_number).
pub fn biot<T: Float>(h: T, l: T, k: T) -> Result<T, Error> {
    let h = check("h", h, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let k = check("k", k, Rule::Positive)?;
    ratio(&[h, l], &[k])
}

/// Compares heat carried by moving fluid with heat spreading by diffusion. Use it to compare heat transport along a flow.
///
/// The Peclet number `Pe = v l / alpha`, computed by the scaled method.
///
/// # Usage
///
/// Compare heat advection with thermal diffusion; use [`crate::mass_peclet`]
/// for mass transport instead. In SI, `v` is in m/s, `l` in m, `alpha` in m²/s.
/// All inputs must be finite: `v >= 0`, `l > 0`, `alpha > 0`.
/// Use thermal diffusivity, not conductivity; zero speed gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `v < 0`, `l <= 0`, or `alpha <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::peclet;
/// // Illustrative SI test numbers, not material property data.
/// let value = peclet(3.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// [`crate::mass_peclet`] uses mass diffusivity; [`fourier`] uses elapsed time instead of speed.
///
/// # References
/// Method: [docs/methods/heat.md#peclet](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#peclet).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::mass::mass_peclet`] for substance transport instead.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Péclet number](https://en.wikipedia.org/wiki/P%C3%A9clet_number).
pub fn peclet<T: Float>(v: T, l: T, alpha: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    let alpha = check("alpha", alpha, Rule::Positive)?;
    ratio(&[v, l], &[alpha])
}

/// Compares heat transfer at a surface with the heat carried by a flow. Use it to compare heating or cooling at different flow speeds.
///
/// The Stanton number `St = h / (rho v cp)`, computed by the scaled method.
///
/// # Usage
///
/// Normalize heat transfer by heat capacity flow; use [`nusselt`] for conduction scaling.
/// In SI, `h` is in W/(m²·K), `rho` in kg/m³, `v` in m/s, and `cp` in J/(kg·K).
/// All inputs must be finite: `h >= 0`, `rho > 0`, `v > 0`, `cp > 0`.
/// Use mass-specific heat, not volumetric heat capacity; zero speed is invalid.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `h < 0`, `rho <= 0`, `v <= 0`, or `cp <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::stanton;
/// // Illustrative SI test numbers, not material property data.
/// let value = stanton(3.0_f64, 2.0, 1.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 0.375_f64.to_bits());
/// ```
///
/// # See also
///
/// [`nusselt`] scales with conductivity; [`peclet`] compares advection with diffusion.
///
/// # References
/// Method: [docs/methods/heat.md#stanton](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#stanton).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::nusselt`] to compare the surface coefficient with conduction instead.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Stanton number](https://en.wikipedia.org/wiki/Stanton_number).
pub fn stanton<T: Float>(h: T, rho: T, v: T, cp: T) -> Result<T, Error> {
    let h = check("h", h, Rule::NonNegative)?;
    let rho = check("rho", rho, Rule::Positive)?;
    let v = check("v", v, Rule::Positive)?;
    let cp = check("cp", cp, Rule::Positive)?;
    ratio(&[h], &[rho, v, cp])
}

/// Compares elapsed time with the time for heat to spread across a length. Use it to compare heating or cooling at different times.
///
/// The Fourier number `Fo = alpha t / l^2`, computed by the scaled method.
///
/// # Usage
///
/// Measure thermal diffusion over an elapsed time; use [`peclet`] for flow advection.
/// In SI, `alpha` is in m²/s, `t` in s, and `l` in m.
/// All inputs must be finite: `alpha > 0`, `t >= 0`, `l > 0`.
/// Use thermal diffusivity, not conductivity; pass length, not its square. Zero time gives zero.
/// Use one coherent unit system; choose `f64` if inputs or results exceed finite `f32` range.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument in signature order that is nonfinite
/// or violates the bounds: `alpha <= 0`, `t < 0`, or `l <= 0`.
/// [`Error::NoValue`] means the result overflows the chosen float type.
///
/// # Examples
///
/// ```
/// use ricemath_dimensional::fourier;
/// // Illustrative SI test numbers, not material property data.
/// let value = fourier(2.0_f64, 3.0, 4.0).unwrap();
/// assert_eq!(value.to_bits(), 0.375_f64.to_bits());
/// ```
///
/// # See also
///
/// [`peclet`] uses speed instead of time; [`biot`] compares surface transfer with solid conduction.
///
/// # References
/// Method: [docs/methods/heat.md#fourier](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#fourier).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::biot`] alongside it to describe the boundary transfer resistance in a heating problem.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Fourier number](https://en.wikipedia.org/wiki/Fourier_number).
pub fn fourier<T: Float>(alpha: T, t: T, l: T) -> Result<T, Error> {
    let alpha = check("alpha", alpha, Rule::Positive)?;
    let t = check("t", t, Rule::NonNegative)?;
    let l = check("l", l, Rule::Positive)?;
    ratio(&[alpha, t], &[l, l])
}

/// Compares heat from a temperature change with heat needed for vaporization. Use it for boiling or condensation calculations.
///
/// The Jakob number `Ja = cp dt / h_fg`, computed by the scaled method.
/// # Usage
/// Compare sensible heat with latent heat of vaporization. `cp` is specific heat,
/// `dt` is wall minus saturation temperature, and `h_fg` is latent heat.
/// `cp` and latent heat must be positive; `dt` may have either sign. All inputs must be finite.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first bad argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// let y = ricemath_dimensional::heat::jakob(2.0_f64, 3.0, 4.0).unwrap();
/// assert_eq!(y.to_bits(), 1.5_f64.to_bits());
/// ```
/// # See also
/// [`stefan`] is a related heat transfer number.
///
/// # References
/// Method: [docs/methods/heat.md#jakob](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#jakob).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::stefan`] for the corresponding comparison with latent heat of fusion.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, read about [latent heat](https://en.wikipedia.org/wiki/Latent_heat).
pub fn jakob<T: Float>(cp: T, dt: T, h_fg: T) -> Result<T, Error> {
    let cp = check("cp", cp, Rule::Positive)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let h_fg = check("h_fg", h_fg, Rule::Positive)?;
    ratio(&[cp, dt], &[h_fg])
}

/// Compares heat from a temperature change with heat needed for melting. Use it for melting or freezing calculations.
///
/// The Stefan number `Ste = cp dt / l_f`, computed by the scaled method.
/// # Usage
/// Compare sensible heat with latent heat of melting. `cp` is specific heat,
/// `dt` is the temperature difference, and `l_f` is latent heat of melting.
/// `cp` and latent heat must be positive; `dt` may have either sign. All inputs must be finite.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first bad argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// let y = ricemath_dimensional::heat::stefan(2.0_f64, 3.0, 4.0).unwrap();
/// assert_eq!(y.to_bits(), 1.5_f64.to_bits());
/// ```
/// # See also
/// [`jakob`] is a related heat transfer number.
///
/// # References
/// Method: [docs/methods/heat.md#stefan](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#stefan).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::jakob`] when the phase change is vaporization instead.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Stefan number](https://en.wikipedia.org/wiki/Stefan_number).
pub fn stefan<T: Float>(cp: T, dt: T, l_f: T) -> Result<T, Error> {
    let cp = check("cp", cp, Rule::Positive)?;
    let dt = check("dt", dt, Rule::Finite)?;
    let l_f = check("l_f", l_f, Rule::Positive)?;
    ratio(&[cp, dt], &[l_f])
}

/// Compares heat carried along a passage with heat spreading across it. Use it when the distance from the entrance matters.
///
/// The Graetz number `Gz = v d^2 / (x alpha)`, computed by the scaled method.
/// # Usage
/// Measure thermal entrance development. `v` is speed, `d` is diameter,
/// `x` is distance from the entrance, and `alpha` is thermal diffusivity.
/// The first argument must be nonnegative; all others must be positive. All inputs must be finite.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first bad argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// let y = ricemath_dimensional::heat::graetz(2.0_f64, 4.0, 8.0, 2.0).unwrap();
/// assert_eq!(y.to_bits(), 2.0_f64.to_bits());
/// ```
/// # See also
/// [`peclet`] is a related heat transfer number.
///
/// # References
/// Method: [docs/methods/heat.md#graetz](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#graetz).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::peclet`] with diameter as length for the comparison before including axial distance.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, see the [Graetz number](https://en.wikipedia.org/wiki/Graetz_number).
pub fn graetz<T: Float>(v: T, d: T, x: T, alpha: T) -> Result<T, Error> {
    let v = check("v", v, Rule::NonNegative)?;
    let d = check("d", d, Rule::Positive)?;
    let x = check("x", x, Rule::Positive)?;
    let alpha = check("alpha", alpha, Rule::Positive)?;
    ratio(&[v, d, d], &[x, alpha])
}

/// Compares heat supplied at a surface with heat needed to vaporize the flowing mass. Use it to compare boiling conditions.
///
/// The Boiling number `Bg = q / (mass_flux h_fg)`, computed by the scaled method.
/// # Usage
/// Compare heat flux `q` with `mass_flux` times latent heat of vaporization `h_fg`.
/// The first argument must be nonnegative; all others must be positive. All inputs must be finite.
/// Choose `f64` if inputs or the result exceed finite `f32` range; the same rules apply to both types.
/// # Errors
/// [`Error::InvalidInput`]: first bad argument; [`Error::NoValue`]: result overflow.
/// # Examples
/// ```
/// let y = ricemath_dimensional::heat::boiling(8.0_f64, 2.0, 4.0).unwrap();
/// assert_eq!(y.to_bits(), 1.0_f64.to_bits());
/// ```
/// # See also
/// [`jakob`] is a related heat transfer number.
///
/// # References
/// Method: [docs/methods/heat.md#boiling](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/heat.md#boiling).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors; `Transport Phenomena (Bird, R. B.; Stewart, W. E.; Lightfoot, E. N., unknown)`: not read by the authors. Status: complete.
///
/// # How it fits
/// Use [`crate::heat::jakob`] for a temperature-based comparison with vaporization energy.
/// Read about [floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic) on Wikipedia.
/// For the physical comparison, read about [heat flux](https://en.wikipedia.org/wiki/Heat_flux).
pub fn boiling<T: Float>(q: T, mass_flux: T, h_fg: T) -> Result<T, Error> {
    let q = check("q", q, Rule::NonNegative)?;
    let mass_flux = check("mass_flux", mass_flux, Rule::Positive)?;
    let h_fg = check("h_fg", h_fg, Rule::Positive)?;
    ratio(&[q], &[mass_flux, h_fg])
}

// Analytic uncertainty forms; powers are doubled for half-integer exponents.
crate::uncertain::uncertain_functions!(prandtl, prandtl_u, prandtl_propagate, 3; cp: 2, 'P'; mu: 2, 'P'; k: -2, 'P');
crate::uncertain::uncertain_functions!(nusselt, nusselt_u, nusselt_propagate, 3; h: 2, 'N'; l: 2, 'P'; k: -2, 'P');
crate::uncertain::uncertain_functions!(biot, biot_u, biot_propagate, 3; h: 2, 'N'; l: 2, 'P'; k: -2, 'P');
crate::uncertain::uncertain_functions!(peclet, peclet_u, peclet_propagate, 3; v: 2, 'N'; l: 2, 'P'; alpha: -2, 'P');
crate::uncertain::uncertain_functions!(stanton, stanton_u, stanton_propagate, 4; h: 2, 'N'; rho: -2, 'P'; v: -2, 'P'; cp: -2, 'P');
crate::uncertain::uncertain_functions!(fourier, fourier_u, fourier_propagate, 3; alpha: 2, 'P'; t: 2, 'N'; l: -4, 'P');
crate::uncertain::uncertain_functions!(jakob, jakob_u, jakob_propagate, 3; cp: 2, 'P'; dt: 2, 'F'; h_fg: -2, 'P');
crate::uncertain::uncertain_functions!(stefan, stefan_u, stefan_propagate, 3; cp: 2, 'P'; dt: 2, 'F'; l_f: -2, 'P');
crate::uncertain::uncertain_functions!(graetz, graetz_u, graetz_propagate, 4; v: 2, 'N'; d: 4, 'P'; x: -2, 'P'; alpha: -2, 'P');
crate::uncertain::uncertain_functions!(boiling, boiling_u, boiling_propagate, 3; q: 2, 'N'; mass_flux: -2, 'P'; h_fg: -2, 'P');

#[rustfmt::skip]
#[path = "generated/heat.rs"]
mod forms;
pub use forms::*;
