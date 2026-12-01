# Compute dimension matrix rank and integer nullspace

Compute dimension matrix rank and primitive integer nullspace vectors with exact rational Gauss-Jordan elimination. `rank` counts independent dimensions; `nullspace_basis` returns integer powers for dimensionless products (unit 1).

## Compute and check an integer group

Area (m²) and length (m) give a length² / area group. This block runs inside a test returning `Result<(), ricemath_dimensional::Error>`.

```rust
use ricemath_dimensional::{
    Dimension, MAX_VARIABLES, nullspace_basis, product_dimension, rank,
};
let vars = [Dimension::AREA, Dimension::LENGTH]; // m², m; dimensions only
let r = rank(&vars)?;
let mut basis = [[0_i64; MAX_VARIABLES]; MAX_VARIABLES];
let count = nullspace_basis(&vars, &mut basis)?;
assert_eq!(r, 1);
assert_eq!(count, vars.len() - r);
assert_eq!(&basis[0][..vars.len()], &[-1, 2]);
let dimension = product_dimension(&vars, &basis[0][..vars.len()])?;
assert_eq!(dimension, Dimension::DIMENSIONLESS);
println!(
    "Rank: {r}; groups: {count}; powers: {:?}",
    &basis[0][..vars.len()]
);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `vars` | SI base exponents, no measured units | 1 to 16 dimensions; each exponent -16 to 16 | `InvalidInput`, name `vars` |
| `out` | integer exponents, unit 1 | At least variable count minus rank rows of width `MAX_VARIABLES` | `InvalidInput`, name `out` |
| `exponents` for `product_dimension` | powers, unit 1 | One `i64` per variable | `InvalidInput`, name `exponents` |

## Handle errors

Propagate errors with `?` or match `Error::InvalidInput { name, reason }` and correct the dimension list or output size. Keep a wildcard arm for the non-exhaustive `Error`. `Error::NoValue { reason }` means an exact result does not fit. In particular, `product_dimension` requires final base exponents to fit `i32`; valid input powers can still produce an unrepresentable product.

## Accuracy

The [validation report](../validation-report.json) records exact comparisons: `rank` has 26 rows (4 errors, 22 independent-package rows); `nullspace_basis` has 64 (24 errors, 40 independent-package rows); `product_dimension` has 89 (26 errors, 42 independent-package rows). There is no floating rounding in these results. See [matrix](../../spec/matrix.yaml) and [nullspace](../../spec/nullspace.yaml) specifications.

## Avoid pitfalls

Rank zero is valid for dimensionless variables; full column rank gives no groups. The basis has one vector per free column, in column order. Each vector has greatest common divisor 1 and a positive free entry. Read only the returned rows and the first `vars.len()` entries. Dimensions encode powers of M, L, T, I, Θ, N, J, not numeric values or conversion factors. `f32` limits do not apply to this integer API.

## Related

Use [Buckingham pi groups](buckingham-pi-groups.md) to choose repeating variables and retain rational exponents. Use [dimension notation](format-and-parse-dimensions.md) for text input, or [flow numbers](reynolds-mach-and-flow-numbers.md) for numeric evaluations. [`Echelon`](../../src/matrix.rs) exposes the reduced matrix and pivots.
