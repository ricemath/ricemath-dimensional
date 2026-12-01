# ricemath-dimensional

Dimensional analysis in Rust: the dimension of a quantity (exponents of the seven SI base quantities), the
exact rank and rational nullspace of a dimension matrix, Buckingham pi groups for a chosen set of repeating
variables, the text form of a dimension (`M L^-1 T^-2`), and 24 functions for named dimensionless numbers
(Reynolds, Mach, Froude, Euler, Strouhal, Weber, Prandtl, Nusselt, Biot, Grashof, Rayleigh, ...) for `f32`
and `f64`, with a catalog of their definitions. `no_std`, no allocation, no unsafe code, results
bit-identical on every platform (all float math through `libm`).

## Status: started, nothing published

The repository is seeded: the dimension type, exact rationals, the reduced row echelon form and the rank,
the named numbers of flow, the oracle fixtures of every planned function and the gate. The SkyBuild factory
writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

Units: the named numbers are unit-neutral; give every quantity in one coherent system (for example SI).
The crate does not convert units.

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
