//! The catalog of the named dimensionless numbers of the crate: symbol, name, function,
//! definition and the dimensions of the factors.
//!
//! Status: implemented. Row `NUMBER-CATALOG`; tests in `tests/catalog.rs` and spec in
//! `spec/catalog.yaml`.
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

use crate::dimension::Dimension;
use crate::error::{Error, invalid};

/// One factor in `prod factor.name^(factor.exponent / denominator)`.
///
/// # Examples
/// ```
/// use ricemath_dimensional::{Dimension, Factor};
/// let factor = Factor { name: "l", dimension: Dimension::LENGTH, exponent: 1 };
/// assert_eq!(factor.dimension, Dimension::LENGTH);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Factor {
    /// The argument name in the computing function.
    pub name: &'static str,
    /// The dimension of the argument.
    pub dimension: Dimension,
    /// The integer numerator of the factor's power.
    pub exponent: i32,
}

/// A named dimensionless number, defined by a product of powers of its factors.
///
/// # Examples
/// ```
/// use ricemath_dimensional::{find, Number};
/// let number: &Number = find("Fr")?;
/// assert_eq!(number.function, "froude");
/// assert_eq!(number.denominator, 2);
/// # Ok::<(), ricemath_dimensional::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Number {
    /// The exact, case-sensitive symbol.
    pub symbol: &'static str,
    /// The name of the number.
    pub name: &'static str,
    /// The name of the crate function that computes the number.
    pub function: &'static str,
    /// The defining formula as text, using the function's argument names.
    pub definition: &'static str,
    /// The common denominator of the factor powers (2 for Froude, 1 otherwise).
    pub denominator: i32,
    /// The factors, with power `exponent / denominator` for each factor.
    pub factors: &'static [Factor],
}

// Keep each definition together; the factor slices are promoted to static storage.
macro_rules! number {
    ($symbol:literal, $name:literal, $function:literal, $definition:literal, $denominator:literal;
        $( $factor:literal, $exponent:expr, $dimension:ident );+ $(;)?) => {
        Number {
            symbol: $symbol,
            name: $name,
            function: $function,
            definition: $definition,
            denominator: $denominator,
            factors: &[$(Factor {
                name: $factor,
                dimension: Dimension::$dimension,
                exponent: $exponent,
            }),+],
        }
    };
}

static NUMBERS: [Number; 23] = [
    number!("Re", "Reynolds number", "reynolds", "rho v l / mu", 1;
        "rho", 1, DENSITY; "v", 1, SPEED; "l", 1, LENGTH; "mu", -1, DYNAMIC_VISCOSITY),
    number!("Ma", "Mach number", "mach", "v / c", 1;
        "v", 1, SPEED; "c", -1, SPEED),
    number!("Fr", "Froude number", "froude", "v / sqrt(g l)", 2;
        "v", 2, SPEED; "g", -1, ACCELERATION; "l", -1, LENGTH),
    number!("Eu", "Euler number", "euler", "dp / (rho v^2)", 1;
        "dp", 1, PRESSURE; "rho", -1, DENSITY; "v", -2, SPEED),
    number!("Sr", "Strouhal number", "strouhal", "f l / v", 1;
        "f", 1, FREQUENCY; "l", 1, LENGTH; "v", -1, SPEED),
    number!("Kn", "Knudsen number", "knudsen", "lambda / l", 1;
        "lambda", 1, LENGTH; "l", -1, LENGTH),
    number!("We", "Weber number", "weber", "rho v^2 l / sigma", 1;
        "rho", 1, DENSITY; "v", 2, SPEED; "l", 1, LENGTH; "sigma", -1, SURFACE_TENSION),
    number!("Ca", "capillary number", "capillary", "mu v / sigma", 1;
        "mu", 1, DYNAMIC_VISCOSITY; "v", 1, SPEED; "sigma", -1, SURFACE_TENSION),
    number!("Bo", "Bond number", "bond", "drho g l^2 / sigma", 1;
        "drho", 1, DENSITY; "g", 1, ACCELERATION; "l", 2, LENGTH; "sigma", -1, SURFACE_TENSION),
    number!("Sc", "Schmidt number", "schmidt", "nu / d", 1;
        "nu", 1, DIFFUSIVITY; "d", -1, DIFFUSIVITY),
    number!("Sh", "Sherwood number", "sherwood", "hm l / d", 1;
        "hm", 1, SPEED; "l", 1, LENGTH; "d", -1, DIFFUSIVITY),
    number!("Le", "Lewis number", "lewis", "alpha / d", 1;
        "alpha", 1, DIFFUSIVITY; "d", -1, DIFFUSIVITY),
    number!("Pe_m", "mass transfer Peclet number", "mass_peclet", "v l / d", 1;
        "v", 1, SPEED; "l", 1, LENGTH; "d", -1, DIFFUSIVITY),
    number!("Pr", "Prandtl number", "prandtl", "cp mu / k", 1;
        "cp", 1, SPECIFIC_HEAT; "mu", 1, DYNAMIC_VISCOSITY; "k", -1, THERMAL_CONDUCTIVITY),
    number!("Nu", "Nusselt number", "nusselt", "h l / k", 1;
        "h", 1, HEAT_TRANSFER_COEFFICIENT; "l", 1, LENGTH; "k", -1, THERMAL_CONDUCTIVITY),
    number!("Bi", "Biot number", "biot", "h l / k", 1;
        "h", 1, HEAT_TRANSFER_COEFFICIENT; "l", 1, LENGTH; "k", -1, THERMAL_CONDUCTIVITY),
    number!("Pe", "heat transfer Peclet number", "peclet", "v l / alpha", 1;
        "v", 1, SPEED; "l", 1, LENGTH; "alpha", -1, DIFFUSIVITY),
    number!("St", "Stanton number", "stanton", "h / (rho v cp)", 1;
        "h", 1, HEAT_TRANSFER_COEFFICIENT; "rho", -1, DENSITY; "v", -1, SPEED; "cp", -1, SPECIFIC_HEAT),
    number!("Fo", "Fourier number", "fourier", "alpha t / l^2", 1;
        "alpha", 1, DIFFUSIVITY; "t", 1, TIME; "l", -2, LENGTH),
    number!("Gr", "Grashof number", "grashof", "g beta dt l^3 / nu^2", 1;
        "g", 1, ACCELERATION; "beta", 1, EXPANSION_COEFFICIENT; "dt", 1, TEMPERATURE;
        "l", 3, LENGTH; "nu", -2, DIFFUSIVITY),
    number!("Ra", "Rayleigh number", "rayleigh", "g beta dt l^3 / (nu alpha)", 1;
        "g", 1, ACCELERATION; "beta", 1, EXPANSION_COEFFICIENT; "dt", 1, TEMPERATURE;
        "l", 3, LENGTH; "nu", -1, DIFFUSIVITY; "alpha", -1, DIFFUSIVITY),
    number!("Ri", "Richardson number", "richardson", "g beta dt l / v^2", 1;
        "g", 1, ACCELERATION; "beta", 1, EXPANSION_COEFFICIENT; "dt", 1, TEMPERATURE;
        "l", 1, LENGTH; "v", -2, SPEED),
    number!("Ec", "Eckert number", "eckert", "v^2 / (cp dt)", 1;
        "v", 2, SPEED; "cp", -1, SPECIFIC_HEAT; "dt", -1, TEMPERATURE),
];

/// Lists the named comparison numbers that have stored definitions. Use it to browse the meanings of symbols and inputs.
///
/// Returns all 23 numbers in the fixed order documented in this module.
///
/// # Usage
/// Browse definitions and factor dimensions without computing a value; use [`find`]
/// for one symbol. There are no inputs, units, or numeric precision limits.
/// The slice and its factors have static storage and need no allocation.
/// Entries describe formulas, not fluid property data or unit conversions.
///
/// # Examples
/// ```
/// use ricemath_dimensional::catalog;
/// assert_eq!(catalog().len(), 23);
/// ```
///
/// # See also
/// [`find`] looks up one exact symbol; [`crate::reynolds`] computes a cataloged number.
///
/// # References
/// Method: [docs/methods/catalog.md#catalog](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/catalog.md#catalog).
/// Sources: `Fundamentals of Heat and Mass Transfer (Incropera, F. P.; DeWitt, D. P., unknown)`: not read by the authors. Status: open gap: table typed from the stub doc; no source was read.
///
/// # How it fits
/// Use [`crate::catalog::find`] to look up one symbol or [`crate::flow::reynolds`] to calculate a named value.
/// Read about [dimensionless quantities](https://en.wikipedia.org/wiki/Dimensionless_quantity) on Wikipedia.
#[must_use]
pub fn catalog() -> &'static [Number] {
    &NUMBERS
}

/// Looks up the meaning of a named comparison number. Use it when you know its exact symbol.
///
/// Finds a number with the exact symbol, including case and spaces.
///
/// # Usage
/// Look up one definition; use [`catalog`] to browse all entries.
/// `symbol` must exactly match a catalog symbol, such as `Re`; `re` and ` Re`
/// are unknown. No units or float precision apply to this text lookup.
/// The definition is `prod factor.name^(factor.exponent / denominator)`.
///
/// # Errors
/// [`Error::InvalidInput`] with name `symbol` if the symbol is unknown,
/// including an empty string, wrong case, or extra spaces.
///
/// # Examples
/// ```
/// use ricemath_dimensional::find;
/// assert_eq!(find("Re")?.function, "reynolds");
/// # Ok::<(), ricemath_dimensional::Error>(())
/// ```
///
/// # See also
/// [`catalog`] returns all definitions; [`crate::reynolds`] computes the value for `Re`.
///
/// # References
/// Method: [docs/methods/catalog.md#find](https://github.com/ricemath/ricemath-dimensional/blob/main/docs/methods/catalog.md#find).
/// Sources: no outside source (a definition of this library). Status: complete.
///
/// # How it fits
/// Use [`crate::catalog::catalog()`] to list the symbols accepted by this lookup.
/// Read about [linear search](https://en.wikipedia.org/wiki/Linear_search) on Wikipedia.
pub fn find(symbol: &str) -> Result<&'static Number, Error> {
    catalog()
        .iter()
        .find(|number| number.symbol == symbol)
        .ok_or_else(|| invalid("symbol", "must be a known catalog symbol"))
}
