//! Dimensional analysis for Rust: the dimension of a quantity, the rank and the exact rational
//! nullspace of a dimension matrix, Buckingham pi groups, and a catalog of named
//! dimensionless numbers (Reynolds, Prandtl, Nusselt, Grashof, Mach, Biot and more) with their
//! values for `f32` and `f64`.
//!
//! Release 0.1 holds the [`Dimension`] type (the exponents of the seven SI base quantities),
//! exact [`Rational`] arithmetic, the reduced row echelon form ([`matrix::Echelon`]) and the
//! rank of a dimension matrix, an integer basis of its nullspace (the dimensionless groups),
//! the pi groups of a chosen set of repeating variables, the text form of a dimension
//! (`M L^-1 T^-2`), 24 functions for named dimensionless numbers, and a catalog that gives the
//! definition and the dimensions of the factors of each named number. Every float function is
//! generic over the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`matrix`] and [`flow`] are written. Each other function module holds the
//! description of the functions that a row writes; functions are called by their module path,
//! for example `ricemath_dimensional::flow::reynolds`.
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
mod scaled;

pub mod dimension;
pub mod rational;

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

pub use dimension::{BASE_COUNT, BASE_SYMBOLS, Dimension};
pub use error::Error;
pub use float::Float;
pub use matrix::{Echelon, MAX_EXPONENT, MAX_VARIABLES};
pub use rational::Rational;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use flow::{euler, froude, mach, reynolds, reynolds_kinematic};
pub use matrix::{product_dimension, rank};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
