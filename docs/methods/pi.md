# Methods of the pi module (src/pi.rs). Written from the code.

Notation: `n` = `vars.len()` (1 to 16), `r` = rank of the dimension matrix of `vars` (see `docs/methods/matrix.md#echelonnew`). All checks of `vars` use `check_variables`: 1 to 16 variables, each exponent at most 16 in magnitude, else `Error::InvalidInput` naming `vars`.

## default_repeating

What it calculates: a default set of repeating variables. Steps: (1) `check_variables`. (2) `Echelon::new(vars)`. (3) If `out.len() < r`, return `Error::InvalidInput` naming `out`. (4) Copy the pivot columns to `out[0..r]` and return `r`. The pivots are the first independent columns in index order.

Derivation: a set of variables is repeating if its columns are independent and as many as the rank `r`. In `Echelon::new` a column gets a pivot exactly when it is not a combination of the earlier columns (a nonzero entry is left below the current rank after the earlier columns are cleared), so the pivots are the columns that raise the rank when the columns are taken in index order. The pivot columns of `R` are the unit columns `e_0 .. e_{r-1}`, so they are independent, and there are `r` of them. Hence the pivot columns of the original matrix are independent (row operations keep each linear relation between the columns) and `r` in number, a repeating set.

## repeating_by_preference

What it calculates: the first independent variables when the variables are taken in the order `order`. Steps: (1) `check_variables`. (2) `order.len()` must equal `n`, else `Error::InvalidInput` naming `order`; each index must be less than `n` and appear once (`check_indices`, name `order`). (3) Build the columns in the order of `order` and form `Echelon::new` of them. (4) If `out.len() < r`, return `Error::InvalidInput` naming `out`. (5) For each pivot position `p`, write `order[p]` to `out`. Return `r`.

Derivation: the code permutes the columns by `order` and applies the argument of `default_repeating`: a permuted position gets a pivot exactly when its column is not a combination of the earlier permuted columns, that is, when it raises the rank of the set kept so far. This is the greedy choice: go through the variables in the order and keep each one that raises the rank. The kept columns are independent by construction. They number `r`: if fewer, some skipped column would lie outside their span, but a skipped column is in the span of the earlier kept ones, so every column is in the span of the kept ones, the rank of the kept set is `r`, and `r` independent columns are `r` in number (the exchange property of independent sets). `order[p]` maps the permuted position back to the variable index.

## is_repeating_set

What it calculates: whether `repeating` is a valid repeating set. Steps: (1) `check_variables`. (2) `check_indices` (range and no duplicate; name `repeating`). (3) `r` = rank of `vars`. (4) Return true when `repeating.len() == r` and the rank of the dimension matrix of the chosen variables alone is `r`. An empty set is valid exactly when `r = 0`.

Derivation: by the definition above a set is repeating if its columns are independent and as many as the rank `r`. Independent columns have rank equal to their count. So the set is repeating exactly when `repeating.len() == r` and the rank of the chosen columns alone is `r` (that rank is at most the count, and equal to the count only for independent columns). With `r = 0` all variables are dimensionless and only the empty set passes.

## pi_groups

What it calculates: the Buckingham pi groups of the repeating set. For each variable `q` that is not repeating, in increasing order of `q`, the group is `vars[q] * prod_j vars[repeating[j]]^a_j`, and the exponents `a_j` make it dimensionless.

Equation: with `d_q` the exponent column of variable `q`, `sum_j a_j d_{repeating[j]} = -d_q`.

Derivation: put the repeating columns first (r independent columns `c_0 .. c_{r-1}`), then the other columns, and bring the matrix to reduced row echelon form `R`. A row operation is a left multiplication by an invertible matrix, so each linear relation between the columns is unchanged. The repeating columns are independent, so in `R` they are the first `r` unit columns, and the free column `p` of `R` is `sum_j R[j][p] e_j`. The same relation holds for the original columns: `col_p = sum_j R[j][p] c_j`. The group needs `col_p + sum_j a_j c_j = 0` (the dimension of the product is zero), and the `c_j` are independent, so `a_j = -R[j][p]`. This is exact in the rational numbers, and the solution is unique.

Steps the code does: (1) `check_variables`. (2) `r` = rank. (3) `check_repeating`: each index less than `n`, no index twice, `repeating.len() == r`, and the rank of the repeating variables alone equal to `r`; else `Error::InvalidInput` naming `repeating`. (4) `k = n - r`; if `out.len() < k`, `Error::InvalidInput` naming `out`. (5) `permuted`: repeating columns first, then the others in increasing index order. (6) `Echelon::new` of the permuted columns. (7) For each group at column `p = r + g`: fill the row with 0, set `out[g][repeating[j]] = -R[j][p]` (`checked_neg`; `Error::NoValue` on overflow), then `out[g][q] = 1`. Return `k`. Rows from `k` on are not changed.

## pi_value

What it calculates: the value of a pi group `prod_j x_j^{a_j}` for positive values `x_j`. Equation: the product of the powers. Steps: (1) `half_powers`: `group` holds 1 to 16 exponents, each with denominator 1 or 2 and magnitude at most 16, stored as the integer `h_j = 2 a_j`; else `Error::InvalidInput` naming `group`. (2) `values` must have the length of `group` and each value must be finite and positive, else `Error::InvalidInput` naming `values`. (3) `evaluate`: collect each `x_j` `|h_j|` times in a numerator list (for `h_j > 0`) or a denominator list (for `h_j < 0`); the result is `sqrt(prod numerator / prod denominator)`, with `crate::scaled::sqrt_ratio` (scaled arithmetic, so that the intermediate products do not overflow). Because `prod x^{h/2} = sqrt(prod x^h)`, this is the product of the powers. Overflow of the result gives `Error::NoValue`. This is a definition (a product of powers); the square root form is the code.

## prototype_value

What it calculates: the value of the variable `unknown` in the prototype that keeps the pi group equal to the model group.

Equation: the condition is `prod_j m_j^{a_j} = prod_j p_j^{a_j}` with `a_u = +1` or `-1` for the unknown index `u`. Derivation: divide by the powers of the other variables: `p_u^{a_u} = m_u^{a_u} prod_{j != u} (m_j / p_j)^{a_j}`. Raise both sides to the power `a_u`; since `a_u^2 = 1`, `p_u = m_u prod_{j != u} (m_j / p_j)^{a_j a_u}`.

Steps the code does: (1) `half_powers` (name `group`). (2) `model` and `prototype` each have the length of `group` and positive finite values (names `model`, `prototype`). (3) `unknown` must be less than `group.len()` and `|h_u| = 2`, else `Error::InvalidInput` naming `unknown`. (4) `evaluate` with `sign = h_u / 2`: the unknown contributes `m_u` twice to the numerator (the square root of `m_u^2`); each other `j` contributes `m_j` and `p_j` `|h_j|` times to the numerator and denominator lists, swapped when `h_j * sign < 0`; then `sqrt_ratio`. The result is the square root of `m_u^2 prod (m_j/p_j)^{h_j a_u}`, which equals the equation above. The prototype entry at `unknown` is read by the checks and not used. `Error::NoValue` when the result overflows.
