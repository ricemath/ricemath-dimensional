# Methods of the dimension module (src/dimension.rs). Written from the code.

A `Dimension` holds seven `i32` exponents, in the order M, L, T, I, Θ, N, J (`BASE_SYMBOLS`). Each function below is a definition: the exponent vector of a product of quantities is the sum of the vectors, a quotient is the difference, a power k is the vector times k.

## Dimension::new

What it calculates: the dimension with the seven exponents given in the order m, l, t, i, theta, n, j. It stores them in `exponents` and does nothing else. It cannot fail.

## Dimension::is_dimensionless

What it calculates: true when every exponent is 0. Step: test `e == 0` for all seven entries.

## Dimension::product

Equation: `exponents[i] = a[i] + b[i]` for each of the seven base dimensions. Step: `zip_with` applies `i32::checked_add` to each pair. If one sum leaves the `i32` range the function returns `Error::NoValue` (too large); no exponent is wrapped.

## Dimension::quotient

Equation: `exponents[i] = a[i] - b[i]`. Step: `zip_with` applies `i32::checked_sub`; an overflow gives `Error::NoValue`.

## Dimension::power

Equation: `exponents[i] = k * a[i]` for an integer k (negative and 0 allowed). Step: `zip_with` applies `i32::checked_mul` to each exponent; an overflow gives `Error::NoValue`. The power 0 gives the dimensionless vector.
