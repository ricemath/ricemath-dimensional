# Methods of the nullspace module (src/nullspace.rs). Written from the code.

## nullspace_basis

What it calculates: integer vectors `k` with `D k = 0`, where D is the dimension matrix of `vars`: the exponents of the dimensionless products of the variables (pi groups).

Steps the code does: (1) `check_variables`. (2) `Echelon::new(vars)`. (3) count = variables - rank; if `out` holds fewer than count vectors, return `Error::InvalidInput` naming `out`. (4) For each non-pivot (free) column in increasing order: set entry `free` to 1, set each pivot entry to the negative of the echelon entry in the free column, and leave the other entries at 0. (5) Make the vector integer and primitive: multiply by the least common multiple of the denominators, then divide by the greatest common divisor of the entries (the gcd uses Euclid's remainder loop; the lcm is `a / gcd * b`). Any `i64` overflow gives `Error::NoValue`. (6) Write the vector to `out` and return the count.

Valid range: 1 to 16 variables; exponent magnitude at most 16. The vectors depend on the variable order only through the pivot choice.

Source: the null space of a matrix from its reduced row echelon form, a textbook linear algebra method. No source was read, so this function stays in the gap list.
