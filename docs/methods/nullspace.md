# Methods of the nullspace module (src/nullspace.rs). Written from the code.

## nullspace_basis

What it calculates: integer vectors `k` with `D k = 0`, where D is the dimension matrix of `vars`: the exponents of the dimensionless products of the variables (pi groups).

Steps the code does: (1) `check_variables`. (2) `Echelon::new(vars)`. (3) count = variables - rank; if `out` holds fewer than count vectors, return `Error::InvalidInput` naming `out`. (4) For each non-pivot (free) column in increasing order: set entry `free` to 1, set each pivot entry to the negative of the echelon entry in the free column, and leave the other entries at 0. (5) Make the vector integer and primitive: multiply by the least common multiple of the denominators, then divide by the greatest common divisor of the entries (the gcd uses Euclid's remainder loop; the lcm is `a / gcd * b`). Any `i64` overflow gives `Error::NoValue`. (6) Write the vector to `out` and return the count.

Derivation: the exponents `k` of a product with no dimension satisfy `D k = 0` (`D` is the dimension matrix; each base unit scales alone). The reduced row echelon form `R = E D` has the same solutions (`E` is invertible), so `R k = 0`. With pivot columns `p_i` (unit columns `e_i`) and free columns `f`, row `i` of `R k = 0` reads `k[p_i] + sum over free f of R[i][f] k[f] = 0`, so `k[p_i] = - sum_f R[i][f] k[f]`: the free entries are arbitrary and fix the pivot entries. Taking one free entry as 1 and the others as 0 gives one vector for each free column `f`: `k[f] = 1`, `k[p_i] = -R[i][f]`, 0 elsewhere. These `n - rank` vectors are independent (each has a 1 where all the others have 0) and every solution is their combination with the free entries as coefficients, so they are a basis. A multiple of a solution is a solution: multiply by the lcm of the denominators to get whole numbers, then divide by the gcd of the entries to get the primitive vector.

Valid range: 1 to 16 variables; exponent magnitude at most 16. The vectors depend on the variable order only through the pivot choice.

Source: the null space of a matrix from its reduced row echelon form, a textbook linear algebra method. No source was read, so this function stays in the gap list.
