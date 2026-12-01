//! Named numbers of mass transfer: Schmidt, Sherwood, Lewis and the mass transfer Peclet number.
//!
//! Status: planned. Row `FLUID-FORCES-AND-MASS-TRANSFER` writes this module and its test file
//! `tests/mass.rs`, and
//! sets `status: implemented` in `spec/mass.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formulas, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn schmidt<T: Float>(nu: T, d: T) -> Result<T, Error>
//! pub fn sherwood<T: Float>(hm: T, l: T, d: T) -> Result<T, Error>
//! pub fn lewis<T: Float>(alpha: T, d: T) -> Result<T, Error>
//! pub fn mass_peclet<T: Float>(v: T, l: T, d: T) -> Result<T, Error>
//! ```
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
//! Use `crate::error::check(name, value, rule)` for each argument (it returns the value).
//! A rule `F, not 0` is `Rule::Finite` and then an explicit test for 0 with the name of the
//! argument and the reason "must not be 0" (no `==` on floats: test `!(x.abs() > T::ZERO)`).
//! A value that is not finite in the type is `Error::NoValue` (`ratio` does this). Copy the
//! docs and tests of `crate::flow` (seed).
