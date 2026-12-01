# Compute heat transfer and convection numbers

Compute Prandtl, Nusselt, Biot, heat transfer Peclet (Péclet), Stanton, Fourier, Grashof, Rayleigh, Richardson and Eckert numbers from coherent SI inputs; every result is dimensionless (unit 1). These functions evaluate definitions with scaled products of powers.

## Compute Nusselt, Biot and Grashof numbers

These are test numbers, not material property data. The block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{Error, biot, eckert, grashof, nusselt};
let h = 3.0_f64; // W/(m² K), heat transfer coefficient
let length = 2.0; // m
let fluid_k = 4.0; // W/(m K)
let solid_k = 8.0; // W/(m K)
assert_eq!(nusselt(h, length, fluid_k)?.to_bits(), 1.5_f64.to_bits());
assert_eq!(biot(h, length, solid_k)?.to_bits(), 0.75_f64.to_bits());
// g (m/s²), beta (K^-1), dt (K), l (m), nu (m²/s)
let gr = grashof(2.0_f64, 1.0, -4.0, 2.0, 4.0)?;
assert_eq!(gr.to_bits(), (-4.0_f64).to_bits());
let zero_dt = eckert(2.0_f64, 4.0, 0.0);
assert!(matches!(zero_dt, Err(Error::InvalidInput { .. })));
Ok(())
```

## Inputs

All inputs must be finite. P means > 0; N means ≥ 0; F allows either sign and zero. The table follows signature order. Both `f32` and `f64` are supported.

| Function | Inputs: name (SI unit), rule | Definition |
|---|---|---|
| `prandtl` | cp (J/(kg K)) P, mu (Pa s) P, k (W/(m K)) P | cp mu / k |
| `nusselt` | h (W/(m² K)) N, l (m) P, fluid k (W/(m K)) P | h l / k |
| `biot` | h (W/(m² K)) N, l (m) P, solid k (W/(m K)) P | h l / k |
| `peclet` | v (m/s) N, l (m) P, alpha (m²/s) P | v l / alpha |
| `stanton` | h (W/(m² K)) N, rho (kg/m³) P, v (m/s) P, cp (J/(kg K)) P | h / (rho v cp) |
| `fourier` | alpha (m²/s) P, t (s) N, l (m) P | alpha t / l² |
| `grashof` | g (m/s²) P, beta (K^-1) F, dt (K) F, l (m) P, nu (m²/s) P | g beta dt l³ / nu² |
| `rayleigh` | g (m/s²) P, beta (K^-1) F, dt (K) F, l (m) P, nu (m²/s) P, alpha (m²/s) P | g beta dt l³ / (nu alpha) |
| `richardson` | g (m/s²) P, beta (K^-1) F, dt (K) F, l (m) P, v (m/s) P | g beta dt l / v² |
| `eckert` | v (m/s) N, cp (J/(kg K)) P, dt (K) F and nonzero | v² / (cp dt) |

## Handle errors

Propagate errors with `?`. `Error::InvalidInput { name, reason }` names the first invalid argument in signature order. `Error::NoValue { reason }` means the result is not finite in the chosen type; consider `f64` or revise the inputs. Keep a wildcard arm when matching the non-exhaustive `Error`.

## Accuracy

The [validation report](../validation-report.json) gives worst measured route O errors in units of `eps * |oracle| + tiny`, not general relative-error guarantees:

| Function | f64 | f32 |
|---|---|---|
| `prandtl` | 8.308e-1 | 4.101e-1 |
| `nusselt` | 0.000e0 | 2.517e-1 |
| `biot` | 0.000e0 | 3.906e-1 |
| `peclet` | 0.000e0 | 2.646e-1 |
| `stanton` | 0.000e0 | 3.203e-1 |
| `fourier` | 7.284e-1 | 1.110e-1 |
| `grashof` | 7.336e-1 | 1.022e0 |
| `rayleigh` | 5.323e-1 | 6.498e-1 |
| `richardson` | 0.000e0 | 5.389e-1 |
| `eckert` | 5.035e-1 | 2.747e-1 |

## Avoid pitfalls

Use fluid conductivity for Nusselt and solid conductivity for Biot. Thermal diffusivity `alpha` is not conductivity `k`; kinematic viscosity `nu` is not dynamic viscosity `mu`. Use a temperature difference for `dt`, not an absolute temperature. Grashof, Rayleigh and Richardson retain the sign of `beta dt`; Eckert retains the sign of `dt`. Zero numerator factors give zero after all inputs pass validation. These are definitions, not heat transfer correlations or property data. The recorded textbook sources are Incropera and DeWitt and Bird, Stewart and Lightfoot; [heat](../../spec/heat.yaml) and [convection](../../spec/convection.yaml) specifications record `read: none`, `locator: missing`.

## Related

Use [mass transfer numbers](mass-transfer-dimensionless-numbers.md) for mass diffusivity, [flow numbers](reynolds-mach-and-flow-numbers.md) for Reynolds, or [catalog lookup](lookup-dimensionless-number-definitions.md) for symbols and factors. Return to the [guide index](index.md).
