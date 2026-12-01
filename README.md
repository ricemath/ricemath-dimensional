# ricemath-dimensional

Dimensional analysis in Rust: the dimension of a quantity (exponents of the seven SI base quantities), the
exact rank and rational nullspace of a dimension matrix, Buckingham pi groups for a chosen set of repeating
variables, the text form of a dimension (`M L^-1 T^-2`), and 24 functions for named dimensionless numbers
(Reynolds, Mach, Froude, Euler, Strouhal, Weber, Prandtl, Nusselt, Biot, Grashof, Rayleigh, ...) for `f32`
and `f64`, with a catalog of their definitions. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all float math through `libm`).

## Status: release 0.1 is ready for the owner's decision

All functions of release 0.1 are written (`PLAN.md`). Nothing is on crates.io yet; the crate has
`publish = false`. The owner steps are in `docs/release-checklist-0.1.md`.

The exact functions are checked against two exact routes (Python `Fraction` elimination and integer
determinants) and numpy and scipy; the named numbers against mpmath at 60 and 100 digits and the Python
package `fluids`.

```rust
use ricemath_dimensional::Dimension;
use ricemath_dimensional::flow::reynolds;
use ricemath_dimensional::matrix::rank;

// Drag on a sphere: force, diameter, speed, density, viscosity: 5 - 3 = 2 groups.
let vars = [
    Dimension::FORCE,
    Dimension::LENGTH,
    Dimension::SPEED,
    Dimension::DENSITY,
    Dimension::DYNAMIC_VISCOSITY,
];
assert_eq!(rank(&vars), Ok(3));

// Test numbers: water-like fluid at 1.5 m/s in a 5 cm pipe.
let re = reynolds(998.2_f64, 1.5, 0.05, 1.002e-3).unwrap();
assert!(re > 7.47e4 && re < 7.48e4);
```

The pi groups of the same sphere drag problem, with density, speed and diameter as repeating variables:

```rust
use ricemath_dimensional::{Dimension, MAX_VARIABLES, Rational, pi_groups};

// Order: force, diameter, speed, density, viscosity.
let vars = [
    Dimension::FORCE,
    Dimension::LENGTH,
    Dimension::SPEED,
    Dimension::DENSITY,
    Dimension::DYNAMIC_VISCOSITY,
];
let mut out = [[Rational::ZERO; MAX_VARIABLES]; 2];
assert_eq!(pi_groups(&vars, &[3, 2, 1], &mut out), Ok(2));

// F / (rho v^2 D^2) and mu / (rho v D): one exponent for each variable.
let expected = [[1_i64, -2, -2, -1, 0], [0, -1, -1, -1, 1]];
for (group, exponents) in out.iter().zip(expected) {
    for (got, want) in group.iter().zip(exponents) {
        assert_eq!(*got, Rational::from_int(want));
    }
}
```

A named number from the catalog, then its function. The values are test numbers, not property data:

```rust
use ricemath_dimensional::{find, prandtl};

let number = find("Pr").unwrap();
assert_eq!(number.function, "prandtl");
assert_eq!(number.definition, "cp mu / k");

// Test numbers: cp = 4000, mu = 0.001, k = 0.5.
let pr = prandtl(4000.0_f64, 0.001, 0.5).unwrap();
assert!((pr - 8.0).abs() < 1e-12);
```

Units: the named numbers are unit-neutral; give every quantity in one coherent system (for example SI).
The crate does not convert units.

## Functions

All 33 public functions. The f64 and f32 columns hold the largest route O error from
`docs/validation-report.json`, in units of `eps * |o| + tiny` of the fixture row (`o` is the oracle value);
`exact` means that the results are compared as exact values. In the domains, `P` is finite and greater
than 0, `N` is finite and not negative, `F` is finite with any sign. "Matrix input" is 1 to 16 variables
with `|exponent| <= 16`.

| Function | What it gives | Domain | Method | f64 | f32 |
|---|---|---|---|---|---|
| `catalog` | the catalog of the 23 named dimensionless numbers of the crate (symbol, name, function, definition, factors with dimensions and exponents) | 23 entries in a fixed order | static array | exact | exact |
| `find` | the lookup of a catalog entry by symbol | exact symbol, case-sensitive | exact comparison of the symbol | exact | exact |
| `rank` | the rank of the dimension matrix (the number of independent dimensions) | matrix input | exact Gauss-Jordan elimination | exact | exact |
| `product_dimension` | the dimension of a product of powers of the variables | matrix input | exponent sums in `i128` | exact | exact |
| `nullspace_basis` | a basis of the dimensionless groups: one primitive integer exponent vector for each free column | matrix input; `out.len() >= n - rank` | reduced row echelon form, scaled to primitive integers | exact | exact |
| `default_repeating` | the default repeating variables (the pivot columns) | matrix input | pivot columns | exact | exact |
| `pi_groups` | the Buckingham pi groups of a chosen set of repeating variables, with exact rational exponents | matrix input; `rank` distinct independent repeating indices | repeating columns first, then Gauss-Jordan | exact | exact |
| `format_dimension` | the text form of a dimension (`M L^-1 T^-2`) in a caller buffer | every `i32` exponent; buffer long enough | grammar of design point G7 | exact | exact |
| `parse_dimension` | the dimension of a text form | text of the G7 grammar; sums within `i32` | grammar of design point G7 | exact | exact |
| `reynolds` | the Reynolds number from the dynamic viscosity | rho P, v N, l P, mu P | scaled product of powers | 7.947e-1 | 3.629e-1 |
| `reynolds_kinematic` | the Reynolds number from the kinematic viscosity | v N, l P, nu P | scaled product of powers | 8.773e-1 | 3.883e-1 |
| `mach` | the Mach number | v N, c P | scaled product of powers | 0.000e0 | 2.475e-1 |
| `froude` | the Froude number | v N, g P, l P | square root of the scaled quotient | 0.000e0 | 5.825e-1 |
| `euler` | the Euler number | dp F, rho P, v P | scaled product of powers | 5.625e-1 | 4.986e-1 |
| `strouhal` | the Strouhal number | f N, l P, v P | scaled product of powers | 7.500e-1 | 1.875e-1 |
| `knudsen` | the Knudsen number | lambda P, l P | scaled product of powers | 0.000e0 | 3.020e-1 |
| `weber` | the Weber number | rho P, v N, l P, sigma P | scaled product of powers | 0.000e0 | 3.687e-1 |
| `capillary` | the capillary number | mu P, v N, sigma P | scaled product of powers | 8.936e-1 | 5.030e-1 |
| `bond` | the Bond number | drho F, g P, l P, sigma P | scaled product of powers | 5.099e-1 | 6.865e-1 |
| `schmidt` | the Schmidt number | nu P, d P | scaled product of powers | 0.000e0 | 4.613e-1 |
| `sherwood` | the Sherwood number | hm N, l P, d P | scaled product of powers | 0.000e0 | 4.906e-1 |
| `lewis` | the Lewis number | alpha P, d P | scaled product of powers | 0.000e0 | 1.107e-1 |
| `mass_peclet` | the mass transfer Peclet number | v N, l P, d P | scaled product of powers | 0.000e0 | 3.369e-1 |
| `prandtl` | the Prandtl number | cp P, mu P, k P | scaled product of powers | 8.308e-1 | 4.101e-1 |
| `nusselt` | the Nusselt number | h N, l P, k P | scaled product of powers | 0.000e0 | 2.517e-1 |
| `biot` | the Biot number | h N, l P, k P | scaled product of powers | 0.000e0 | 3.906e-1 |
| `peclet` | the heat transfer Peclet number | v N, l P, alpha P | scaled product of powers | 0.000e0 | 2.646e-1 |
| `stanton` | the Stanton number | h N, rho P, v P, cp P | scaled product of powers | 0.000e0 | 3.203e-1 |
| `fourier` | the Fourier number | alpha P, t N, l P | scaled product of powers | 7.284e-1 | 1.110e-1 |
| `grashof` | the Grashof number | g P, beta F, dt F, l P, nu P | scaled product of powers | 7.336e-1 | 1.022e0 |
| `rayleigh` | the Rayleigh number | g P, beta F, dt F, l P, nu P, alpha P | scaled product of powers | 5.323e-1 | 6.498e-1 |
| `richardson` | the Richardson number | g P, beta F, dt F, l P, v P | scaled product of powers | 0.000e0 | 5.389e-1 |
| `eckert` | the Eckert number | v N, cp P, dt F and not 0 | scaled product of powers | 5.035e-1 | 2.747e-1 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
