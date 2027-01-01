//! Dimensional analysis for Rust: the dimension of a quantity, the rank and the exact rational
//! nullspace of a dimension matrix, Buckingham pi groups, and a catalog of named
//! dimensionless numbers (Reynolds, Prandtl, Nusselt, Grashof, Mach, Biot and more) with their
//! values for `f32` and `f64`.
//!
//! Release 0.1 holds the [`Dimension`] type (the exponents of the seven SI base quantities),
//! exact [`Fraction`] arithmetic, the reduced row echelon form ([`matrix::Echelon`]) and the
//! rank of a dimension matrix, an integer basis of its nullspace (the dimensionless groups),
//! the pi groups of a chosen set of repeating variables, the text form of a dimension
//! (`M L^-1 T^-2`), 24 functions for named dimensionless numbers, and a catalog that gives the
//! definition and the dimensions of the factors of each named number. Every float function is
//! generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! Every analysis function and the catalog types are available at the crate root:
//!
//! ```
//! use ricemath_dimensional::{
//!     rank, product_dimension, nullspace_basis, default_repeating, pi_groups,
//!     format_dimension, parse_dimension, catalog, find, Number, Factor,
//!     reynolds, reynolds_kinematic, mach, froude, euler, strouhal, knudsen,
//!     weber, capillary, bond, schmidt, sherwood, lewis, mass_peclet, prandtl,
//!     nusselt, biot, peclet, stanton, fourier, grashof, rayleigh, richardson, eckert,
//! };
//! assert_eq!(find("Re").unwrap().function, "reynolds");
//! ```
//!
//! The exact part works in integer and rational arithmetic and has no rounding. The float part
//! is unit-neutral: the caller gives every quantity in one coherent system of units (for
//! example SI). It is `no_std` without the default feature `std`. It allocates nothing. All
//! float math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_dimensional::Dimension;
//! use ricemath_dimensional::flow::reynolds;
//! use ricemath_dimensional::matrix::rank;
//! // Pipe flow: pressure drop, diameter, length, density, viscosity, speed, roughness.
//! let vars = [
//!     Dimension::PRESSURE,
//!     Dimension::LENGTH,
//!     Dimension::LENGTH,
//!     Dimension::DENSITY,
//!     Dimension::DYNAMIC_VISCOSITY,
//!     Dimension::SPEED,
//!     Dimension::LENGTH,
//! ];
//! assert_eq!(rank(&vars), Ok(3)); // 7 - 3 = 4 dimensionless groups
//! // Test numbers: water-like fluid at 1.5 m/s in a 5 cm pipe.
//! let re = reynolds(998.2_f64, 1.5, 0.05, 1.002e-3).unwrap();
//! assert!(re > 7.47e4 && re < 7.48e4);
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;
mod scaled;

pub mod dimension;
pub mod rational;

pub mod batch;
pub mod catalog;
pub mod convection;
pub mod flow;
pub mod forces;
pub mod heat;
pub mod mass;
pub mod matrix;
pub mod notation;
pub mod nullspace;
pub mod pi;
pub mod uncertain;

pub use dimension::{BASE_COUNT, BASE_SYMBOLS, Dimension};
pub use error::Error;
pub use float::Float;
pub use matrix::{Echelon, MAX_EXPONENT, MAX_VARIABLES};
pub use num_core::Fraction;
pub use number::ExactNumber;

/// The old name of [`Fraction`], the shared exact fraction type. Use `Fraction`.
///
/// # Examples
///
/// A type name in user code still builds, with a deprecation warning:
///
/// ```compile_fail
/// #![deny(deprecated)]
/// let _one: ricemath_dimensional::Rational = ricemath_dimensional::Fraction::ONE;
/// ```
#[deprecated(
    since = "0.2.0",
    note = "use `Fraction`, the shared exact fraction type"
)]
pub type Rational = Fraction;

// Root-level functions and catalog types.
pub use catalog::{Factor, Number, catalog, find};
pub use convection::{eckert, grashof, rayleigh, richardson};
pub use flow::{euler, froude, mach, reynolds, reynolds_kinematic};
pub use forces::{bond, capillary, knudsen, strouhal, weber};
pub use heat::{biot, fourier, nusselt, peclet, prandtl, stanton};
pub use mass::{lewis, mass_peclet, schmidt, sherwood};
pub use matrix::{product_dimension, rank};
pub use notation::{format_dimension, parse_dimension};
pub use nullspace::nullspace_basis;
pub use pi::{default_repeating, pi_groups};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
/// ```
/// use ricemath_dimensional::VERSION;
/// assert!(!VERSION.is_empty());
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Integer and exact-ratio forms.
pub use convection::{eckert_ratio, grashof_ratio, rayleigh_ratio, richardson_ratio};
pub use flow::{euler_ratio, froude_ratio, mach_ratio, reynolds_kinematic_ratio, reynolds_ratio};
pub use forces::{
    archimedes_ratio, bond_ratio, capillary_ratio, cauchy_ratio, dean_ratio, ekman_ratio,
    galilei_ratio, hartmann_ratio, morton_ratio, ohnesorge_ratio, rossby_ratio,
    stokes_number_ratio, strouhal_ratio, weber_ratio,
};
pub use heat::{
    biot_ratio, boiling_ratio, fourier_ratio, graetz_ratio, jakob_ratio, nusselt_ratio,
    peclet_ratio, prandtl_ratio, stanton_ratio, stefan_ratio,
};
pub use mass::{
    damkohler_ratio, lewis_ratio, mass_biot_ratio, mass_peclet_ratio, mass_stanton_ratio,
    schmidt_ratio, sherwood_ratio, thiele_modulus_ratio,
};

// Optional uncertainty forms.
pub use convection::{
    eckert_propagate, eckert_u, grashof_propagate, grashof_u, rayleigh_propagate, rayleigh_u,
    richardson_propagate, richardson_u,
};
pub use flow::{
    euler_propagate, euler_u, froude_propagate, froude_u, mach_propagate, mach_u,
    reynolds_kinematic_propagate, reynolds_kinematic_u, reynolds_propagate, reynolds_u,
};
pub use forces::{
    archimedes_propagate, archimedes_u, bond_propagate, bond_u, capillary_propagate, capillary_u,
    cauchy_propagate, cauchy_u, dean_propagate, dean_u, ekman_propagate, ekman_u,
    galilei_propagate, galilei_u, hartmann_propagate, hartmann_u, knudsen_propagate, knudsen_u,
    morton_propagate, morton_u, ohnesorge_propagate, ohnesorge_u, rossby_propagate, rossby_u,
    stokes_number_propagate, stokes_number_u, strouhal_propagate, strouhal_u, weber_propagate,
    weber_u,
};
pub use heat::{
    biot_propagate, biot_u, boiling_propagate, boiling_u, fourier_propagate, fourier_u,
    graetz_propagate, graetz_u, jakob_propagate, jakob_u, nusselt_propagate, nusselt_u,
    peclet_propagate, peclet_u, prandtl_propagate, prandtl_u, stanton_propagate, stanton_u,
    stefan_propagate, stefan_u,
};
pub use mass::{
    damkohler_propagate, damkohler_u, lewis_propagate, lewis_u, mass_biot_propagate, mass_biot_u,
    mass_peclet_propagate, mass_peclet_u, mass_stanton_propagate, mass_stanton_u,
    schmidt_propagate, schmidt_u, sherwood_propagate, sherwood_u, thiele_modulus_propagate,
    thiele_modulus_u,
};

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
