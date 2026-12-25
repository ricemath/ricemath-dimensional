# Methods of the matrix module (src/matrix.rs). Written from the code.

The dimension matrix has 7 rows (the base dimensions) and one column for each variable; entry (i, j) is the exponent i of variable j. At most `MAX_VARIABLES` = 16 variables and an exponent magnitude of at most `MAX_EXPONENT` = 16 are accepted by `check_variables`; otherwise `Error::InvalidInput` names `vars`.

## Echelon::new

What it calculates: the reduced row echelon form of the dimension matrix over the rational numbers, with its rank and pivot columns.

Steps the code does: (1) `check_variables`. (2) Fill a 7 by 16 table of `Rational` with the exponents. (3) For each column in order, while the rank is below 7, call `eliminate`: find the first row at or below the current rank with a nonzero entry in that column; if none, go to the next column; else swap that row to the rank position, divide it by its entry in the column, and subtract the right multiple of it from every other row (head and tail), so the column becomes a unit column; record the column as a pivot and add 1 to the rank. (4) Return the table. The arithmetic is exact (checked rational arithmetic); an overflow of a numerator or denominator gives `Error::NoValue`. The loop is finite: at most 16 columns, at most 7 pivots.

Source: Gauss-Jordan elimination, a textbook algorithm. No source was read, so this function stays in the gap list.

## Echelon::*

The plain accessors: `rank` (the number of pivots found), `variables` (the number of columns given), `pivots` (the first `rank` pivot column indices) and `entry(row, column)` (a table entry; 0 outside the table). Each returns a stored field or a bounded lookup. They cannot fail.

## rank

What it calculates: the rank of the dimension matrix of `vars`. Step: build `Echelon::new(vars)` and return its `rank`. It returns the same errors as `Echelon::new`. The rank is the number of pivot columns, which by definition is the number of independent variables.

## product_dimension

Equation: `exponents[i] = sum over j of k[j] * vars[j].exponents[i]` for the 7 base dimensions. Steps: `check_variables`; the length of `exponents` must equal the length of `vars` (else `Error::InvalidInput` naming `exponents`); sum each base dimension in `i128`; convert to `i32`, and an overflow gives `Error::NoValue`. It is the dimension of the product of the variables raised to the given integer powers; a definition.
