//! Named numbers of fluid forces: Strouhal, Knudsen, Weber, capillary and Bond.
//!
//! Status: planned. Row `FLUID-FORCES-AND-MASS-TRANSFER` writes this module and its test file
//! `tests/forces.rs`, and
//! sets `status: implemented` in `spec/forces.yaml`. Nothing else is in this file yet.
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
