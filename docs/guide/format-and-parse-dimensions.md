# Format and parse SI base dimensions

Format and parse SI base dimensions such as pressure, `M L^-1 T^-2`, with `format_dimension` and `parse_dimension`. This is dimension notation, not unit parsing: enter mass, length and time powers, not kg, m or s.

## Compute a dimension from text and print it

Pressure measured in Pa has dimension M L^-1 T^-2. This block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{Dimension, format_dimension, parse_dimension};
let pressure = parse_dimension("M * L^-1 * T^-2")?;
assert_eq!(pressure, Dimension::PRESSURE);
let mut buffer = [0_u8; 64]; // UTF-8 bytes, not characters
let text = format_dimension(pressure, &mut buffer)?;
assert_eq!(text, "M L^-1 T^-2");
println!("Pressure dimension: {text}");
assert_eq!(parse_dimension(text)?, pressure);
assert_eq!(parse_dimension("Theta")?, Dimension::TEMPERATURE);
assert_eq!(parse_dimension("1")?, Dimension::DIMENSIONLESS);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `d` | SI base exponents, no measured units | Every `i32` exponent, in M L T I Θ N J order | Cannot store an exponent outside `i32` |
| `buf` | UTF-8 bytes | Enough bytes for the entire formatted text | `InvalidInput`, name `buf` |
| `text` | dimension text | Symbols M L T I Θ N J or Theta; optional `^` and signed decimal `i32`; separators space, `*`, `·`; `1` alone | `InvalidInput`, name `text`; overflowing exponent sums give `NoValue` |

## Handle errors

Use `?` to propagate errors. For `Error::InvalidInput { name, reason }`, enlarge `buf` or correct `text`. For `Error::NoValue { reason }`, reduce an overflowing exponent sum. Keep a wildcard arm when matching the non-exhaustive `Error`. Do not treat invalid text as dimensionless.

## Accuracy

The [validation report](../validation-report.json) compares text and dimensions exactly: `format_dimension` has 30 rows (10 errors); `parse_dimension` has 37 (13 errors). Neither has independent-package rows. There is no floating approximation. See [the notation specification](../../spec/notation.yaml).

## Avoid pitfalls

`Θ` occupies two UTF-8 bytes. `Theta` is an input alias; formatting uses `Θ`. Repeated symbols add their exponents: `L L` is `L^2`. Empty text, tabs, `/`, unknown symbols and mixed `1` tokens are invalid. Exponents must be integers, not fractions. The dimensionless format is `1`; zero exponents are omitted. The parser supports every `i32` exponent, but matrix APIs restrict their magnitude to 16. `f32` is not used here, and parsing never converts measured units.

## Related

Use [matrix rank and nullspace](dimension-matrix-rank-and-nullspace.md) or [Buckingham pi groups](buckingham-pi-groups.md) after parsing dimensions. Use [flow numbers](reynolds-mach-and-flow-numbers.md) for numeric dimensionless values. [`Dimension`](../../src/dimension.rs) provides checked products, quotients and integer powers.
