//! Named numbers of heat transfer: Prandtl, Nusselt, Biot, Peclet, Stanton and Fourier.
//!
//! Status: planned. Row `HEAT-TRANSFER-AND-CONVECTION` writes this module and its test file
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
