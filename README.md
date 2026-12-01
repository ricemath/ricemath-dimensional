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

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
