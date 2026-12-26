# Find Buckingham pi groups from repeating variables

Find dimensionless Buckingham pi (π) groups with exact rational exponents using `default_repeating` and `pi_groups`. Supply dimensions, not measured values or units. E. Buckingham's theorem gives one group per non-repeating variable; the crate solves exponents by rational Gauss-Jordan elimination.

## Compute groups with fractional exponents

This test uses area (m²) and length (m), so the group is length / sqrt(area), with unit 1. The block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{Dimension, Fraction, MAX_VARIABLES, default_repeating, pi_groups};
let vars = [Dimension::AREA, Dimension::LENGTH]; // m², m; dimensions only
let mut repeating = [0; MAX_VARIABLES];
let r = default_repeating(&vars, &mut repeating)?;
let mut groups = [[Fraction::ZERO; MAX_VARIABLES]; MAX_VARIABLES];
let count = pi_groups(&vars, &repeating[..r], &mut groups)?;
assert_eq!(count, 1);
assert_eq!(groups[0][0], Fraction::new(-1, 2).unwrap());
assert_eq!(groups[0][1], Fraction::ONE);
println!("Repeating indices: {:?}", &repeating[..r]);
println!(
    "Group exponents (area, length): {:?}",
    &groups[0][..vars.len()]
);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `vars` | SI base exponents, no measured units | 1 to 16 dimensions; each exponent -16 to 16 | `InvalidInput`, name `vars` |
| `repeating` | variable indices, unit 1 | Distinct indices below variable count; count equals rank; columns independent | `InvalidInput`, name `repeating` |
| `out` for `default_repeating` | index storage | At least rank entries | `InvalidInput`, name `out` |
| `out` for `pi_groups` | rational exponents, unit 1 | At least variable count minus rank rows, each of width `MAX_VARIABLES` | `InvalidInput`, name `out` |

## Handle errors

Propagate errors with `?`, as above, or match `Error::InvalidInput { name, reason }` to repair the named input. Keep a wildcard arm because `Error` is non-exhaustive. `Error::NoValue { reason }` reports an exact result that cannot fit its integer type; do not replace it with zero. [PLAN G6](../../PLAN.md#design-points) bounds elimination arithmetic within the allowed matrix domain.

## Accuracy

The [validation report](../validation-report.json) compares exact results without rounding: `default_repeating` has 44 rows (23 error rows, 21 independent-package rows); `pi_groups` has 159 (88 error rows, 71 independent-package rows). These are fixture counts, not floating error estimates. See [the specification](../../spec/pi.yaml).

## Avoid pitfalls

The default set is the first independent columns, not a search for convenient groups. Reordering variables can change that choice. A rank-zero matrix accepts an empty repeating set. Groups follow non-repeating variable index order, and only the returned rows are results. Fractional group exponents are valid even though base dimension exponents are integers. `f32` is not used in this exact API; converting exponents to floats loses exactness.

## Related

Use [rank and integer nullspace](dimension-matrix-rank-and-nullspace.md) for primitive integer groups. Use [dimension notation](format-and-parse-dimensions.md) to enter dimensions, or [Reynolds and flow numbers](reynolds-mach-and-flow-numbers.md) to evaluate named definitions. [`product_dimension`](../../src/matrix.rs) checks integer group dimensions.
