//! The catalog of the named dimensionless numbers of the crate: symbol, name, function,
//! definition and the dimensions of the factors.
//!
//! Status: planned. Row `NUMBER-CATALOG` writes this module and its test file
//! `tests/catalog.rs`, and sets `status: implemented` in `spec/catalog.yaml`. Nothing else is in
//! this file yet.
//!
//! Types and functions to write (keep them exactly; derive `Clone, Copy, Debug, PartialEq, Eq`
//! for both types):
//!
//! ```text
//! pub struct Factor { pub name: &'static str, pub dimension: Dimension, pub exponent: i32 }
//! pub struct Number { pub symbol: &'static str, pub name: &'static str,
//!     pub function: &'static str, pub definition: &'static str, pub denominator: i32,
//!     pub factors: &'static [Factor] }
//! pub fn catalog() -> &'static [Number]
//! pub fn find(symbol: &str) -> Result<&'static Number, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/catalog.yaml` | `catalog`, `find` | `exact.tsv catalog`, `find` |
//!
//! The number is `prod factor.name^(factor.exponent / denominator)`; `function` is the name of
//! the function of this crate that computes it (module path `crate::<module>::<function>`), and
//! its factors are the arguments of that function. `find` compares the symbol exactly (case
//! and spaces count); an unknown symbol is `Error::InvalidInput` with the name `symbol`.
//!
//! The entries, in this order (symbol | name | function | definition | denominator | factors as
//! `name exponent dimension`, the dimension as a constant of `crate::Dimension`). The fixture
//! rows `catalog` hold the same entries as text (layout in `PLAN.md`, "Fixture layout"):
//!
//! ```text
//! Re | Reynolds number | reynolds | rho v l / mu | 1 | rho 1 DENSITY, v 1 SPEED, l 1 LENGTH, mu -1 DYNAMIC_VISCOSITY
//! Ma | Mach number | mach | v / c | 1 | v 1 SPEED, c -1 SPEED
//! Fr | Froude number | froude | v / sqrt(g l) | 2 | v 2 SPEED, g -1 ACCELERATION, l -1 LENGTH
//! Eu | Euler number | euler | dp / (rho v^2) | 1 | dp 1 PRESSURE, rho -1 DENSITY, v -2 SPEED
//! Sr | Strouhal number | strouhal | f l / v | 1 | f 1 FREQUENCY, l 1 LENGTH, v -1 SPEED
//! Kn | Knudsen number | knudsen | lambda / l | 1 | lambda 1 LENGTH, l -1 LENGTH
//! We | Weber number | weber | rho v^2 l / sigma | 1 | rho 1 DENSITY, v 2 SPEED, l 1 LENGTH, sigma -1 SURFACE_TENSION
//! Ca | capillary number | capillary | mu v / sigma | 1 | mu 1 DYNAMIC_VISCOSITY, v 1 SPEED, sigma -1 SURFACE_TENSION
//! Bo | Bond number | bond | drho g l^2 / sigma | 1 | drho 1 DENSITY, g 1 ACCELERATION, l 2 LENGTH, sigma -1 SURFACE_TENSION
//! Sc | Schmidt number | schmidt | nu / d | 1 | nu 1 DIFFUSIVITY, d -1 DIFFUSIVITY
//! Sh | Sherwood number | sherwood | hm l / d | 1 | hm 1 SPEED, l 1 LENGTH, d -1 DIFFUSIVITY
//! Le | Lewis number | lewis | alpha / d | 1 | alpha 1 DIFFUSIVITY, d -1 DIFFUSIVITY
//! Pe_m | mass transfer Peclet number | mass_peclet | v l / d | 1 | v 1 SPEED, l 1 LENGTH, d -1 DIFFUSIVITY
//! Pr | Prandtl number | prandtl | cp mu / k | 1 | cp 1 SPECIFIC_HEAT, mu 1 DYNAMIC_VISCOSITY, k -1 THERMAL_CONDUCTIVITY
//! Nu | Nusselt number | nusselt | h l / k | 1 | h 1 HEAT_TRANSFER_COEFFICIENT, l 1 LENGTH, k -1 THERMAL_CONDUCTIVITY
//! Bi | Biot number | biot | h l / k | 1 | h 1 HEAT_TRANSFER_COEFFICIENT, l 1 LENGTH, k -1 THERMAL_CONDUCTIVITY
//! Pe | heat transfer Peclet number | peclet | v l / alpha | 1 | v 1 SPEED, l 1 LENGTH, alpha -1 DIFFUSIVITY
//! St | Stanton number | stanton | h / (rho v cp) | 1 | h 1 HEAT_TRANSFER_COEFFICIENT, rho -1 DENSITY, v -1 SPEED, cp -1 SPECIFIC_HEAT
//! Fo | Fourier number | fourier | alpha t / l^2 | 1 | alpha 1 DIFFUSIVITY, t 1 TIME, l -2 LENGTH
//! Gr | Grashof number | grashof | g beta dt l^3 / nu^2 | 1 | g 1 ACCELERATION, beta 1 EXPANSION_COEFFICIENT, dt 1 TEMPERATURE, l 3 LENGTH, nu -2 DIFFUSIVITY
//! Ra | Rayleigh number | rayleigh | g beta dt l^3 / (nu alpha) | 1 | g 1 ACCELERATION, beta 1 EXPANSION_COEFFICIENT, dt 1 TEMPERATURE, l 3 LENGTH, nu -1 DIFFUSIVITY, alpha -1 DIFFUSIVITY
//! Ri | Richardson number | richardson | g beta dt l / v^2 | 1 | g 1 ACCELERATION, beta 1 EXPANSION_COEFFICIENT, dt 1 TEMPERATURE, l 1 LENGTH, v -2 SPEED
//! Ec | Eckert number | eckert | v^2 / (cp dt) | 1 | v 2 SPEED, cp -1 SPECIFIC_HEAT, dt -1 TEMPERATURE
//! ```
//!
//! Keep the catalog a `static` array (no allocation). Each entry is dimensionless:
//! `crate::matrix::product_dimension` of the factor dimensions with the factor exponents is
//! `Dimension::DIMENSIONLESS` (a route P test).
