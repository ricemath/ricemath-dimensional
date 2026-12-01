# Compute Reynolds, Mach, Froude and fluid force numbers

Compute Reynolds (Re), Mach (Ma), Froude (Fr), Euler (Eu), Strouhal, Knudsen, Weber, capillary and Bond numbers from coherent SI inputs. Results are dimensionless (unit 1). These functions evaluate definitions using scaled products of powers; Froude uses a square root. They do not supply fluid properties or correlations.

## Compute Reynolds and Mach numbers

These are test numbers, not material property data. The block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{mach, reynolds, reynolds_kinematic};
let density = 2.0_f64; // kg/m³
let speed = 3.0; // m/s
let length = 4.0; // m
let viscosity = 2.0; // Pa s
let sound_speed = 4.0; // m/s
let re = reynolds(density, speed, length, viscosity)?;
assert!((re - 12.0).abs() < 1e-12);
assert_eq!(reynolds_kinematic(speed, length, viscosity / density)?, re);
println!(
    "Re = {re}; Ma = {} (both unit 1)",
    mach(speed, sound_speed)?
);
Ok(())
```

## Inputs

All inputs must be finite. P means > 0; N means ≥ 0; F allows either sign and zero. Violations return `InvalidInput` with the argument name. The table follows signature order; SI units are examples of one coherent system.

| Function | Inputs: name (SI unit), rule | Definition |
|---|---|---|
| `reynolds` | rho (kg/m³) P, v (m/s) N, l (m) P, mu (Pa s) P | rho v l / mu |
| `reynolds_kinematic` | v (m/s) N, l (m) P, nu (m²/s) P | v l / nu |
| `mach` | v (m/s) N, c (m/s) P | v / c |
| `froude` | v (m/s) N, g (m/s²) P, l (m) P | v / sqrt(g l) |
| `euler` | dp (Pa) F, rho (kg/m³) P, v (m/s) P | dp / (rho v²) |
| `strouhal` | f (Hz) N, l (m) P, v (m/s) P | f l / v |
| `knudsen` | lambda (m) P, l (m) P | lambda / l |
| `weber` | rho (kg/m³) P, v (m/s) N, l (m) P, sigma (N/m) P | rho v² l / sigma |
| `capillary` | mu (Pa s) P, v (m/s) N, sigma (N/m) P | mu v / sigma |
| `bond` | drho (kg/m³) F, g (m/s²) P, l (m) P, sigma (N/m) P | drho g l² / sigma |

## Handle errors

Propagate errors with `?`. Match `Error::InvalidInput { name, reason }` to correct the first invalid argument in signature order. `Error::NoValue { reason }` means the result is not finite in the chosen type; consider `f64` or revise the inputs. Keep a wildcard arm for the non-exhaustive `Error`. Never silently replace either error with zero.

## Accuracy

The [validation report](../validation-report.json) gives these worst measured route O errors in units of `eps * |oracle| + tiny`, not relative-error guarantees:

| Function | f64 | f32 |
|---|---|---|
| `reynolds` | 7.947e-1 | 3.629e-1 |
| `reynolds_kinematic` | 8.773e-1 | 3.883e-1 |
| `mach` | 0.000e0 | 2.475e-1 |
| `froude` | 0.000e0 | 5.825e-1 |
| `euler` | 5.625e-1 | 4.986e-1 |
| `strouhal` | 7.500e-1 | 1.875e-1 |
| `knudsen` | 0.000e0 | 3.020e-1 |
| `weber` | 0.000e0 | 3.687e-1 |
| `capillary` | 8.936e-1 | 5.030e-1 |
| `bond` | 5.099e-1 | 6.865e-1 |

## Avoid pitfalls

Use one coherent unit system; the crate does not convert units. `mu` is dynamic viscosity; `nu = mu / rho` is kinematic viscosity. Signed `dp` and `drho` give signed Euler and Bond numbers. Zero numerator speed is allowed, but denominator speed must be positive; zero mean free path is invalid. Scaled products avoid intermediate overflow, but inputs must fit `f32` or `f64` and final overflow still fails. Tiny results can underflow; no nonzero relative accuracy is promised there. See [flow](../../spec/flow.yaml), [forces](../../spec/forces.yaml), and [PLAN](../../PLAN.md#sources-and-validation-routes).

## Related

Use [Buckingham pi groups](buckingham-pi-groups.md) to derive groups, [matrix nullspace](dimension-matrix-rank-and-nullspace.md) to check dimensions, and [dimension notation](format-and-parse-dimensions.md) to display them. [`find` and `catalog`](../../src/catalog.rs) provide definitions and factor dimensions; [heat and mass functions](../../README.md#find-a-function-by-quantity) cover other named numbers.
