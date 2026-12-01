# Look up dimensionless number definitions and factors

Look up dimensionless number symbols, definitions and factor dimensions with `find` and `catalog`; entries describe dimensionless quantities (unit 1), with SI base exponents for each input factor.

## Compute factor powers from a catalog entry

The catalog stores definitions, not numerical property values. This block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{Dimension, Error, catalog, find};
let re = find("Re")?;
assert_eq!(re.name, "Reynolds number");
assert_eq!(re.function, "reynolds");
assert_eq!(re.definition, "rho v l / mu");
assert_eq!(catalog().len(), 23);
let froude = find("Fr")?;
assert_eq!(froude.denominator, 2);
let speed = froude.factors.iter().find(|factor| factor.name == "v");
assert!(
    speed.is_some_and(|factor| factor.dimension == Dimension::SPEED && factor.exponent == 2)
);
assert!(matches!(
    find("re"),
    Err(Error::InvalidInput { name: "symbol", .. })
));
Ok(())
```

## Inputs

| Function or field | Unit | Valid range or meaning | Outside range |
|---|---|---|---|
| `catalog()` | Definitions, no physical units | No arguments; returns a static slice of 23 entries | Infallible |
| `find(symbol)` | Text | Exact case-sensitive catalog symbol; spaces count | `InvalidInput`, name `symbol` |
| `Factor.dimension` | SI base exponents | Order M, L, T, I, Θ, N, J | Metadata, not a unit conversion |
| `Factor.exponent`, `Number.denominator` | Powers, unit 1 | Factor power is exponent / denominator | Metadata, not measured values |

## Handle errors

Propagate `find` errors with `?` or match `Error::InvalidInput { name, reason }`. Unknown symbols fail; names and synonyms are not accepted. Keep a wildcard arm for the non-exhaustive `Error`. `catalog` returns a borrowed static slice without a `Result`.

## Accuracy

The [validation report](../validation-report.json) compares catalog text and metadata exactly: `catalog` has 23 rows and no error rows; `find` has 29 rows including 6 errors. Both have no independent-package rows. These are exact comparisons, not a floating accuracy claim. The [catalog specification](../../spec/catalog.yaml) records textbook definitions from Incropera and DeWitt and Bird, Stewart and Lightfoot with `read: none`, `locator: missing`.

## Avoid pitfalls

The catalog uses `Sr` for Strouhal and `St` for Stanton; `Pe` means heat transfer and `Pe_m` means mass transfer. `Re` selects `reynolds`; `reynolds_kinematic` is another numeric input form, not another catalog entry. Froude has denominator 2: divide every stored exponent by that denominator. `Number.function` is text; call the named root function to compute a value. The catalog does not provide unit conversions, material data or correlations.

## Related

Use [flow numbers](reynolds-mach-and-flow-numbers.md), [heat transfer numbers](heat-transfer-and-convection-numbers.md) or [mass transfer numbers](mass-transfer-dimensionless-numbers.md) for numeric values. Use [dimension notation](format-and-parse-dimensions.md) to format factor dimensions, or [Buckingham pi groups](buckingham-pi-groups.md) to derive groups. Return to the [guide index](index.md).
