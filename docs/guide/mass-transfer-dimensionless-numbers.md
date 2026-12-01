# Compute mass transfer dimensionless numbers

Compute Schmidt (Sc), Sherwood (Sh), Lewis (Le) and mass transfer Peclet (Péclet, Pe_m) numbers from coherent SI inputs with `schmidt`, `sherwood`, `lewis` and `mass_peclet`; results are dimensionless (unit 1).

## Compute diffusion and mass transfer ratios

The scaled product of powers evaluates each definition. These are test numbers, not material property data. The block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{Error, lewis, mass_peclet, schmidt, sherwood};
let nu = 2.0_f64; // m²/s, kinematic viscosity
let d = 4.0; // m²/s, mass diffusivity
let alpha = 8.0; // m²/s, thermal diffusivity
let hm = 3.0; // m/s, mass transfer coefficient
let length = 2.0; // m
assert_eq!(schmidt(nu, d)?.to_bits(), 0.5_f64.to_bits());
assert_eq!(lewis(alpha, d)?.to_bits(), 2.0_f64.to_bits());
assert_eq!(sherwood(hm, length, d)?.to_bits(), 1.5_f64.to_bits());
assert_eq!(
    mass_peclet(0.0_f64, length, d)?.to_bits(),
    0.0_f64.to_bits()
);
assert!(matches!(
    schmidt(nu, 0.0),
    Err(Error::InvalidInput { name: "d", .. })
));
Ok(())
```

## Inputs

All inputs must be finite. P means > 0; N means ≥ 0. The table follows signature order. Both `f32` and `f64` are supported.

| Function | Inputs: name (SI unit), rule | Definition |
|---|---|---|
| `schmidt` | nu (m²/s) P, d (m²/s) P | nu / d |
| `sherwood` | hm (m/s) N, l (m) P, d (m²/s) P | hm l / d |
| `lewis` | alpha (m²/s) P, d (m²/s) P | alpha / d |
| `mass_peclet` | v (m/s) N, l (m) P, d (m²/s) P | v l / d |

## Handle errors

Propagate errors with `?`. `Error::InvalidInput { name, reason }` names the first invalid argument in signature order, including NaN and infinity. `Error::NoValue { reason }` means the result is not finite in the chosen type; consider `f64` or revise the inputs. Keep a wildcard arm when matching the non-exhaustive `Error`.

## Accuracy

The [validation report](../validation-report.json) gives worst measured route O errors in units of `eps * |oracle| + tiny`, not general relative-error guarantees:

| Function | f64 | f32 |
|---|---|---|
| `schmidt` | 0.000e0 | 4.613e-1 |
| `sherwood` | 0.000e0 | 4.906e-1 |
| `lewis` | 0.000e0 | 1.107e-1 |
| `mass_peclet` | 0.000e0 | 3.369e-1 |

## Avoid pitfalls

Supply mass diffusivity `d`, not thermal diffusivity `alpha`, in the denominator. Schmidt uses kinematic viscosity, not dynamic viscosity. Sherwood uses a coefficient in m/s. Zero `hm` or numerator speed is valid; zero length or diffusivity is invalid even when the numerator is zero. These functions do not infer coefficients, convert units or supply properties. The [mass specification](../../spec/mass.yaml) records textbook definitions from Incropera and DeWitt and Bird, Stewart and Lightfoot with `read: none`, `locator: missing`.

## Related

Use [heat transfer numbers](heat-transfer-and-convection-numbers.md) for thermal Peclet, [flow numbers](reynolds-mach-and-flow-numbers.md) for Reynolds, or [catalog lookup](lookup-dimensionless-number-definitions.md) for exact symbols. Return to the [guide index](index.md).
