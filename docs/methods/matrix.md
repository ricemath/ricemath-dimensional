# Methods of the matrix module (src/matrix.rs). Written from the code.

The dimension matrix has 7 rows (the base dimensions) and one column for each variable; entry (i, j) is the exponent i of variable j. At most `MAX_VARIABLES` = 16 variables and an exponent magnitude of at most `MAX_EXPONENT` = 16 are accepted by `check_variables`; otherwise `Error::InvalidInput` names `vars`.

## Echelon::new

What it calculates: the reduced row echelon form of the dimension matrix over the rational numbers, with its rank and pivot columns.

Steps the code does: (1) `check_variables`. (2) Fill a 7 by 16 table of `Rational` with the exponents. (3) For each column in order, while the rank is below 7, call `eliminate`: find the first row at or below the current rank with a nonzero entry in that column; if none, go to the next column; else swap that row to the rank position, divide it by its entry in the column, and subtract the right multiple of it from every other row (head and tail), so the column becomes a unit column; record the column as a pivot and add 1 to the rank. (4) Return the table. The arithmetic is exact (checked rational arithmetic); an overflow of a numerator or denominator gives `Error::NoValue`. The loop is finite: at most 16 columns, at most 7 pivots.

Derivation: let `A` be the 7 by `n` dimension matrix with columns `a_j` (the exponent vectors of `vars`). (1) A product of the variables with exponents `k` has the exponent vector `A k`; it has no dimension if and only if `A k = 0`, because each base unit scales alone. (2) Each step of `eliminate` is one of three row operations: swap two rows, divide a row by a nonzero rational, subtract a multiple of one row from another. Each is a left multiplication by an invertible matrix `E`, and `E A k = 0` if and only if `A k = 0`, so the solutions of the system do not change. (3) The loop takes the columns in order. When column `c` has a nonzero entry in a row at or below the current rank `r`, that row is moved to position `r`, divided by the entry, and subtracted from every other row; column `c` becomes the unit column `e_r` and the earlier unit columns stay unchanged, because the pivot row has a zero entry in each earlier pivot column (those columns are already cleared below row `r`, and the row was only used below `r`). (4) When column `c` has only zeros at or below row `r`, then, after the earlier eliminations, column `c` is a combination of the earlier pivot columns only; it gets no pivot and is a free column. (5) After the last column, the pivot columns are unit columns `e_0 .. e_{r-1}`, the rows from `r` on are zero, and `rank` = `r` is the number of pivots. The rank of a matrix does not change under invertible row operations, and the pivot columns are independent, so `r` is the rank of `A`. (6) The arithmetic is in the rational numbers, so there is no rounding; an overflow gives `Error::NoValue`.

## Echelon::*

The plain accessors: `rank` (the number of pivots found), `variables` (the number of columns given), `pivots` (the first `rank` pivot column indices) and `entry(row, column)` (a table entry; 0 outside the table). Each returns a stored field or a bounded lookup. They cannot fail.

## rank

What it calculates: the rank of the dimension matrix of `vars`. Step: build `Echelon::new(vars)` and return its `rank`. It returns the same errors as `Echelon::new`. The rank is the number of pivot columns, which by definition is the number of independent variables.

## product_dimension

Equation: `exponents[i] = sum over j of k[j] * vars[j].exponents[i]` for the 7 base dimensions. Steps: `check_variables`; the length of `exponents` must equal the length of `vars` (else `Error::InvalidInput` naming `exponents`); sum each base dimension in `i128`; convert to `i32`, and an overflow gives `Error::NoValue`. It is the dimension of the product of the variables raised to the given integer powers; a definition.
